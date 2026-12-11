/* oxlint-disable anti-slop/no-runtime-typeof, anti-slop/no-unknown-parameters, anti-slop/no-unsafe-dictionary-type -- Scrubbing rewrites string leaves of untrusted JSON in place, so it reads values of any shape. */
import { decodeProtectedHeader } from "jose";
import isCreditCard from "validator/lib/isCreditCard.js";
import isEmail from "validator/lib/isEmail.js";
import isIBAN from "validator/lib/isIBAN.js";
import isJWT from "validator/lib/isJWT.js";
import isMobilePhone from "validator/lib/isMobilePhone.js";

import { findSecrets } from "./secret-rules.ts";

const blockedKeyPatterns = [
  /(?:^|\.)(?:authorization|proxy-authorization|cookie|set-cookie|x-api-key)$/iu,
  /(?:^|[._-])(?:password|passwd|secret|client_secret|api_key|apikey|access_token|refresh_token|token)$/iu,
];

const jwsHeaderStart = /^(?:e[wy]|[ICD7])/u;

function isSignedToken(value: string) {
  if (!jwsHeaderStart.test(value) || !value.includes(".") || !isJWT(value)) {
    return false;
  }

  try {
    return typeof decodeProtectedHeader(value).alg === "string";
  } catch {
    return false;
  }
}

const ibanPrefix = /^[A-Z]{2}\d{2}/u;

function hasIbanPrefix(value: string) {
  const compact = value.includes("-") ? value.replaceAll("-", "") : value;

  return ibanPrefix.test(compact.slice(0, 4).toUpperCase());
}

const tokenValidators = [
  {
    detector: "iban",
    matches: (value: string) =>
      value.length >= 15 &&
      value.length <= 34 &&
      hasIbanPrefix(value) &&
      isIBAN(value),
  },
  { detector: "jwt", matches: isSignedToken },
  {
    detector: "email",
    matches: (value: string) => value.includes("@") && isEmail(value),
  },
] as const;

const tokenPattern = /[^\s"'`=&?,;:()<>{}[\]|]+/gu;

const jwsTokenCandidate =
  /(?:^|[\s"'`=&?,;:()<>{}[\]|])(?:e[wy]|[ICD7])[^\s"'`=&?,;:()<>{}[\]|]*\./u;

const ibanTokenCandidate =
  /(?:^|[\s"'`=&?,;:()<>{}[\]|])-*[A-Z]-*[A-Z]-*\d-*\d/u;

const cardCandidatePattern = /\b\d(?:[ -]?\d){12,18}\b/gu;

const cardCandidate = /\b\d(?:[ -]?\d){12,18}\b/u;

const phoneCandidatePattern =
  /(?<![\w+-])(?:\+\d[\d ()-]{6,17}\d|\(\d{3}\)[ -]?\d{3}[ -]\d{4}|\d{3}[ -]\d{3}[ -]\d{4})(?![\w-]|\.\d)/gu;

const phoneCandidate = /\+\d|\d{3}[ -]\d{4}\b|\(\d{3}\)/u;

const nonDigits = /\D/gu;

const e164 = /^\+[1-9]\d{7,14}$/u;

function isPhone(value: string) {
  if (value.startsWith("+")) {
    return e164.test(`+${value.replaceAll(nonDigits, "")}`);
  }

  return isMobilePhone(value.replaceAll(nonDigits, ""), "any");
}

export interface ScrubFinding {
  detector: string;
  field: string;
  count: number;
  masked: boolean;
}

export interface ScrubSlot {
  owner: Record<string, unknown>;
  property: string;
  field: string;
}

interface Hit {
  start: number;
  end: number;
  detector: string;
}

interface Scanned {
  slot: ScrubSlot;
  value: string;
  offset: number;
  hits: Hit[];
}

function addValidatorHits(scanned: Scanned) {
  const { value, hits } = scanned;

  if (cardCandidate.test(value)) {
    for (const match of value.matchAll(cardCandidatePattern)) {
      if (isCreditCard(match[0])) {
        hits.push({
          start: match.index,
          end: match.index + match[0].length,
          detector: "card",
        });
      }
    }
  }

  if (phoneCandidate.test(value)) {
    for (const match of value.matchAll(phoneCandidatePattern)) {
      if (isPhone(match[0])) {
        hits.push({
          start: match.index,
          end: match.index + match[0].length,
          detector: "phone",
        });
      }
    }
  }

  if (
    !value.includes("@") &&
    !jwsTokenCandidate.test(value) &&
    !ibanTokenCandidate.test(value.toUpperCase())
  ) {
    return;
  }

  for (const match of value.matchAll(tokenPattern)) {
    for (const { detector, matches } of tokenValidators) {
      if (matches(match[0])) {
        hits.push({
          start: match.index,
          end: match.index + match[0].length,
          detector,
        });
      }
    }
  }
}

function addSecretHits(scanned: Scanned[]) {
  let content = "";

  for (const item of scanned) {
    item.offset = content.length;

    content += `${item.value}\n`;
  }

  if (content.length === 0) {
    return;
  }

  for (const { start, end, detector } of findSecrets(content)) {
    const item = scanned.findLast((candidate) => candidate.offset <= start);

    item?.hits.push({
      start: start - item.offset,
      end: Math.min(end - item.offset, item.value.length),
      detector,
    });
  }
}

function maskedValue({ value, hits }: Scanned) {
  const ranges: Hit[] = [];

  for (const hit of hits.toSorted((left, right) => left.start - right.start)) {
    const last = ranges.at(-1);

    if (last && hit.start < last.end) {
      last.end = Math.max(last.end, hit.end);
    } else {
      ranges.push({ ...hit });
    }
  }

  let masked = value;

  for (const range of ranges.toReversed()) {
    masked = `${masked.slice(0, range.start)}[REDACTED:${range.detector}]${masked.slice(range.end)}`;
  }

  return masked;
}

/** Masks every slot in place and reports what was found by detector and field; a slot under a blocked key name is replaced whole, any other is scanned for cards, phone numbers, IBANs, signed JWTs, emails and vendor secrets. */
// oxlint-disable-next-line typescript/require-await -- The scrubber's contract is asynchronous so callers await it whether it runs inline or is loaded on demand.
export async function scrubSlots(slots: readonly ScrubSlot[]) {
  const findings = new Map<string, ScrubFinding>();

  function record(detector: string, field: string) {
    const id = `${detector}\u0000${field}`;

    const finding = findings.get(id) ?? {
      detector,
      field,
      count: 0,
      masked: true,
    };

    finding.count += 1;

    findings.set(id, finding);
  }

  const scanned: Scanned[] = [];
  const blockedFields = new Map<string, boolean>();

  for (const slot of slots) {
    const value = slot.owner[slot.property];

    if (typeof value !== "string") {
      continue;
    }

    let blocked = blockedFields.get(slot.field);

    if (blocked === undefined) {
      blocked = blockedKeyPatterns.some((pattern) => pattern.test(slot.field));

      blockedFields.set(slot.field, blocked);
    }

    if (!blocked) {
      scanned.push({ slot, value, offset: 0, hits: [] });
    } else if (value !== "" && !value.startsWith("[REDACTED:")) {
      slot.owner[slot.property] = "[REDACTED:blocked_key]";

      record("blocked_key", slot.field);
    }
  }

  addSecretHits(scanned);

  for (const item of scanned) {
    addValidatorHits(item);

    for (const hit of item.hits) {
      record(hit.detector, item.slot.field);
    }

    if (item.hits.length > 0) {
      item.slot.owner[item.slot.property] = maskedValue(item);
    }
  }

  return [...findings.values()];
}

/** Returns `text` with cards, phone numbers, IBANs, signed JWTs, emails and vendor secrets masked as `[REDACTED:<detector>]`. */
export async function scrubString(text: string) {
  const owner = { text };

  await scrubSlots([{ owner, property: "text", field: "" }]);

  return owner.text;
}

type JsonNode = Record<string, unknown>;

function isJsonNode(value: unknown): value is JsonNode {
  return typeof value === "object" && value !== null;
}

interface NumberLeaf {
  node: JsonNode;
  property: string;
  holder: { text: string };
}

function jsonSlots(
  node: JsonNode,
  field: string,
  slots: ScrubSlot[],
  numbers: NumberLeaf[],
  blocked: (field: string) => boolean,
) {
  for (const [property, child] of Object.entries(node)) {
    const childField = Array.isArray(node) ? field : property;

    if (isJsonNode(child)) {
      jsonSlots(child, childField, slots, numbers, blocked);
    } else if (typeof child === "string") {
      slots.push({ owner: node, property, field: childField });
    } else if (
      (typeof child === "number" || typeof child === "boolean") &&
      blocked(childField)
    ) {
      node[property] = String(child);

      slots.push({ owner: node, property, field: childField });
    } else if (typeof child === "number") {
      const holder = { text: String(child) };

      slots.push({ owner: holder, property: "text", field: childField });

      numbers.push({ node, property, holder });
    }
  }
}

function collectKeys(node: JsonNode, keys: Set<string>) {
  for (const [key, child] of Object.entries(node)) {
    if (!Array.isArray(node)) {
      keys.add(key);
    }

    if (isJsonNode(child)) {
      collectKeys(child, keys);
    }
  }
}

function renameKeys(node: JsonNode, names: Readonly<Record<string, string>>) {
  const entries = Object.entries(node);

  for (const [key, child] of entries) {
    if (isJsonNode(child)) {
      renameKeys(child, names);
    }

    const name = names[key];

    if (!Array.isArray(node) && name !== undefined && name !== key) {
      Reflect.deleteProperty(node, key);

      node[name] = child;
    }
  }
}

/** Returns a copy of parsed JSON with every string leaf scrubbed like `scrubString` and every value under a blocked key name replaced by `[REDACTED:blocked_key]`, with findings by detector and key. The input is not changed. */
export async function scrubJson(input: unknown) {
  if (typeof input === "string") {
    return { value: await scrubString(input), findings: [] as ScrubFinding[] };
  }

  const value: unknown = structuredClone(input);
  const slots: ScrubSlot[] = [];

  if (!isJsonNode(value)) {
    return { value, findings: [] as ScrubFinding[] };
  }

  const numbers: NumberLeaf[] = [];

  jsonSlots(value, "", slots, numbers, (field) =>
    blockedKeyPatterns.some((pattern) => pattern.test(field)),
  );

  const findings = await scrubSlots(slots);

  for (const { node, property, holder } of numbers) {
    if (holder.text !== String(node[property])) {
      node[property] = holder.text;
    }
  }

  const keys = new Set<string>();

  collectKeys(value, keys);

  const holder: Record<string, unknown> = {};
  const slotsForKeys: ScrubSlot[] = [];

  for (const key of keys) {
    holder[key] = key;

    slotsForKeys.push({ owner: holder, property: key, field: "" });
  }

  findings.push(...(await scrubSlots(slotsForKeys)));

  const names: Record<string, string> = {};

  for (const key of keys) {
    const name = holder[key];

    if (typeof name === "string") {
      names[key] = name;
    }
  }

  renameKeys(value, names);

  return { value, findings };
}
