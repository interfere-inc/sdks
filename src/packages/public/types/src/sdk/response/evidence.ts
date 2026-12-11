import { isPlainRecord, isString } from "../guards/json.ts";

export const RESPONSE_EVIDENCE_MAX_BYTES = 64 * 1024;

const READ_BUDGET_MS = 1000;

const ERROR_DETAIL_MAX_CHARS = 256;

const BODY_EXCERPT_MAX_CHARS = 2048;

const BODY_EXCERPT_MAX_DEPTH = 6;

const BODY_EXCERPT_MAX_KEYS = 50;

const BODY_EXCERPT_MAX_ITEMS = 20;

const BODY_EXCERPT_KEY_CHARS = 64;

const codePattern = /^[A-Za-z0-9_.:-]{1,64}$/u;

const NON_ERROR_CODES = new Set([
  "0",
  "none",
  "null",
  "false",
  "ok",
  "success",
]);

function isCode(value: unknown): value is string {
  return isString(value) && codePattern.test(value);
}

function isApplicationCode(value: unknown): value is string {
  return isCode(value) && !NON_ERROR_CODES.has(value.toLowerCase());
}

export interface ResponseEvidence {
  status: "captured" | "skipped";
  reason?: string;
  codes: string[];
  applicationError: boolean;
  bodyExcerpt?: string;
}

export function skippedResponseEvidence(reason: string) {
  return {
    status: "skipped",
    reason,
    codes: [] as string[],
    applicationError: false,
  } satisfies ResponseEvidence;
}

// oxlint-disable-next-line anti-slop/no-unknown-parameters -- This boundary validates untrusted JSON from fetch or XHR before retaining only protocol discriminators.
export function responseDiscriminators(body: unknown, status: number) {
  if (!isPlainRecord(body)) {
    return skippedResponseEvidence("unsupported-shape");
  }

  const { code, data, error, errors, error_code, errorCode } = body;

  const errorCandidates = [
    ...(status === 200 ? [] : [code]),
    error_code,
    errorCode,
    ...(isPlainRecord(error) ? [error["code"]] : []),
    ...((status !== 200 || data === null || data === undefined) &&
    Array.isArray(errors)
      ? errors.slice(0, 5)
      : []
    ).flatMap((item) => {
      const extensions = isPlainRecord(item) ? item["extensions"] : undefined;

      return isPlainRecord(extensions) ? [extensions["code"]] : [];
    }),
  ];

  const discriminator = status === 200 ? isApplicationCode : isCode;

  const codes = errorCandidates.filter((value): value is string =>
    discriminator(value),
  );

  return {
    status: "captured",
    codes: [...new Set(codes)],
    applicationError: status === 200 && codes.length > 0,
  } satisfies ResponseEvidence;
}

const PRE_SCRUB_STRING_CHARS = 1024;

const PRE_SCRUB_KEY_CHARS = 256;

const PRE_SCRUB_TEXT_CHARS = 8192;

function sliceUnits(text: string, max: number) {
  const head = text.slice(0, max);

  return text.length > max && /[\uD800-\uDBFF]$/u.test(head)
    ? head.slice(0, -1)
    : head;
}

type Scrubber = typeof import("../scrub/scrub.ts");

type ScrubberLoader = () => Promise<Scrubber>;

const loadScrubberModule: ScrubberLoader = async () =>
  import("../scrub/scrub.ts");

async function loadScrubber(load: ScrubberLoader) {
  try {
    return await load();
  } catch {
    return null;
  }
}

async function scrubbed(text: string, load: ScrubberLoader) {
  const scrubber = await loadScrubber(load);

  if (scrubber === null) {
    return null;
  }

  try {
    return await scrubber.scrubString(text);
  } catch {
    return null;
  }
}

/** The first error message of a JSON error body, scrubbed and cut to 256 characters. */
export async function responseErrorDetail(
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- This boundary reads untrusted JSON error bodies and keeps only one bounded, scrubbed message.
  body: unknown,
  load: ScrubberLoader = loadScrubberModule,
) {
  if (!isPlainRecord(body)) {
    return null;
  }

  const { detail, error, errors, message, title } = body;
  const first: unknown = Array.isArray(errors) ? errors[0] : undefined;

  const text = [
    message,
    detail,
    title,
    error,
    isPlainRecord(error) ? error["message"] : undefined,
    isPlainRecord(first) ? first["message"] : undefined,
  ].find((value): value is string => isString(value) && value.trim() !== "");

  if (text === undefined) {
    return null;
  }

  const clean = await scrubbed(
    sliceUnits(text.trim(), PRE_SCRUB_STRING_CHARS),
    load,
  );

  return clean === null ? null : cut(clean, ERROR_DETAIL_MAX_CHARS);
}

function cut(text: string, max: number) {
  return text.length > max ? `${sliceUnits(text, max - 1)}…` : text;
}

type ExcerptValue =
  | string
  | number
  | boolean
  | null
  | ExcerptValue[]
  | { [key: string]: ExcerptValue };

type ExcerptWalk = (
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- This walks untrusted JSON of any shape, so the value type is open by design.
  value: unknown,
  depth: number,
  cutting: boolean,
) => ExcerptValue;

const excerptValue: ExcerptWalk = (value, depth, cutting) => {
  if (isString(value)) {
    return cutting
      ? cut(value, ERROR_DETAIL_MAX_CHARS)
      : sliceUnits(value, PRE_SCRUB_STRING_CHARS);
  }

  if (Array.isArray(value)) {
    if (depth >= BODY_EXCERPT_MAX_DEPTH) {
      return "…";
    }

    const items: ExcerptValue[] = [];

    for (const item of value.slice(0, BODY_EXCERPT_MAX_ITEMS)) {
      items.push(excerptValue(item, depth + 1, cutting));
    }

    return items;
  }

  if (isPlainRecord(value)) {
    if (depth >= BODY_EXCERPT_MAX_DEPTH) {
      return "…";
    }

    const entries: Record<string, ExcerptValue> = {};

    for (const [key, item] of Object.entries(value).slice(
      0,
      BODY_EXCERPT_MAX_KEYS,
    )) {
      entries[
        cutting
          ? cut(key, BODY_EXCERPT_KEY_CHARS)
          : sliceUnits(key, PRE_SCRUB_KEY_CHARS)
      ] = excerptValue(item, depth + 1, cutting);
    }

    return entries;
  }

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- JSON.parse yields only numbers and booleans beyond the cases above; anything else renders as null.
  return typeof value === "number" || typeof value === "boolean" ? value : null;
};

async function scrubbedExcerpt(
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- This boundary reads untrusted parsed JSON or text of any shape from fetch or XHR.
  body: unknown,
  load: ScrubberLoader,
) {
  if (isString(body)) {
    const text = await scrubbed(
      sliceUnits(body.trim(), PRE_SCRUB_TEXT_CHARS),
      load,
    );

    return text === null ? null : cut(text, BODY_EXCERPT_MAX_CHARS);
  }

  const scrubber = await loadScrubber(load);

  if (scrubber === null) {
    return null;
  }

  try {
    const { value } = await scrubber.scrubJson(excerptValue(body, 0, false));

    return cut(
      JSON.stringify(excerptValue(value, 0, true)),
      BODY_EXCERPT_MAX_CHARS,
    );
  } catch {
    return null;
  }
}

/** A bounded, scrubbed rendering of a failed response body of any shape: depth, keys and items are limited, every string and key is cut to a generous bound, scrubbed of secrets and personal data, and then cut to its final length, and the whole is capped at 2048 characters; null when there is nothing to show or the scrubber is unavailable, so an unscrubbed body is never returned. */
export async function responseBodyExcerpt(
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- This boundary reads untrusted parsed JSON or text of any shape from fetch or XHR.
  body: unknown,
) {
  if (body === null || body === undefined) {
    return null;
  }

  const excerpt = await scrubbedExcerpt(body, loadScrubberModule);

  return excerpt === "" ? null : excerpt;
}

/** Discriminators for a parsed body, plus its excerpt when `bodies` is on and the response failed or reported an application error; a 2xx body is otherwise never retained. */
export async function responseFailureEvidence(
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- This boundary reads untrusted parsed JSON or text of any shape from fetch or XHR.
  body: unknown,
  status: number,
  bodies: boolean,
  load: ScrubberLoader = loadScrubberModule,
) {
  const base: ResponseEvidence = isString(body)
    ? { status: "captured", codes: [], applicationError: false }
    : responseDiscriminators(body, status);

  if (!bodies || (status === 200 && !base.applicationError)) {
    return base;
  }

  if (body === null || body === undefined) {
    return base;
  }

  const bodyExcerpt = await scrubbedExcerpt(body, load);

  if (bodyExcerpt === null) {
    return { ...base, reason: "scrub-unavailable" } satisfies ResponseEvidence;
  }

  if (bodyExcerpt === "") {
    return base;
  }

  const captured: ResponseEvidence = {
    status: "captured",
    codes: base.codes,
    applicationError: base.applicationError,
    bodyExcerpt,
  };

  return captured;
}

function isJsonType(type: string | undefined) {
  return type === "application/json" || type?.endsWith("+json") === true;
}

/** Why a response body is not read, or null when it is bounded JSON; a missing length is allowed only when the stream read enforces the bound. */
export function responseSkipReason(
  getHeader: (name: string) => string | null,
  {
    lengthRequired,
    bodies = false,
  }: { lengthRequired: boolean; bodies?: boolean },
) {
  const length = getHeader("content-length");
  const type = getHeader("content-type")?.split(";", 1)[0]?.trim();

  if (length === null || !/^\d+$/u.test(length)) {
    if (lengthRequired || length !== null) {
      return "no-content-length";
    }
  } else if (Number(length) > RESPONSE_EVIDENCE_MAX_BYTES) {
    return "over-64KiB";
  }

  if (isJsonType(type)) {
    return null;
  }

  if (!(bodies && type?.startsWith("text/") && type !== "text/html")) {
    return "non-json";
  }

  return null;
}

/** Parses at most 64 KiB of a response clone within one second, never consuming the application's body; `cancelFailed` hears a clone cancellation that fails after the read settles. */
export async function readJsonResponse(
  response: Response,
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- Stream cancellation rejects with whatever the host runtime throws.
  cancelFailed: (reason: unknown) => void,
  { raw = false }: { raw?: boolean } = {},
) {
  let clone: Response;

  try {
    clone = response.clone();
  } catch {
    return { skipped: "unreadable" } as const;
  }

  const reader = clone.body?.getReader();

  if (!reader) {
    return { skipped: "empty-body" } as const;
  }

  let timer: ReturnType<typeof setTimeout> | undefined;

  const expired = new Promise<undefined>((resolve) => {
    timer = setTimeout(() => resolve(undefined), READ_BUDGET_MS);
  });

  const decoder = new TextDecoder();
  let bytes = 0;
  let text = "";

  try {
    while (true) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- Read each bounded stream chunk before requesting another.
      const chunk = await Promise.race([reader.read(), expired]);

      if (!chunk) {
        return { skipped: "timeout" } as const;
      }

      if (chunk.done) {
        break;
      }

      bytes += chunk.value.byteLength;

      if (bytes > RESPONSE_EVIDENCE_MAX_BYTES) {
        return { skipped: "over-64KiB" } as const;
      }

      text += decoder.decode(chunk.value, { stream: true });
    }

    const full = text + decoder.decode();
    const body: unknown = raw ? full : JSON.parse(full);

    return { body } as const;
  } catch {
    return { skipped: "invalid-json" } as const;
  } finally {
    clearTimeout(timer);

    // oxlint-disable-next-line promise/prefer-await-to-then -- Tee cancellation can wait for the app to consume its branch; never delay telemetry settlement on it.
    void reader.cancel().catch(cancelFailed);
  }
}

/** Collects bounded response identifiers from a clone, never consuming the application's body. */
export async function fetchResponseEvidence(
  response: Response,
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- Stream cancellation rejects with whatever the host runtime throws.
  cancelFailed: (reason: unknown) => void,
  {
    bodies = false,
    load = loadScrubberModule,
  }: { bodies?: boolean; load?: ScrubberLoader } = {},
) {
  const reason = responseSkipReason((name) => response.headers.get(name), {
    lengthRequired: !bodies,
    bodies: bodies && response.status !== 200,
  });

  if (reason) {
    return skippedResponseEvidence(reason);
  }

  const raw = !isJsonType(
    response.headers.get("content-type")?.split(";", 1)[0]?.trim(),
  );

  const read = await readJsonResponse(response, cancelFailed, { raw });

  return "skipped" in read
    ? skippedResponseEvidence(read.skipped)
    : await responseFailureEvidence(read.body, response.status, bodies, load);
}
