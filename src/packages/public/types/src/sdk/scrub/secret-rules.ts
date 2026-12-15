import { isString } from "../guards/json.ts";
import { creator as aws } from "@secretlint/core/builtin/rules/aws";
import { creator as anthropic } from "@secretlint/core/builtin/rules/anthropic";
import { creator as basicauth } from "@secretlint/core/builtin/rules/basicauth";
import { creator as cloudflare } from "@secretlint/core/builtin/rules/cloudflare";
import { creator as databaseConnectionString } from "@secretlint/core/builtin/rules/database-connection-string";
import { creator as databricks } from "@secretlint/core/builtin/rules/databricks";
import { creator as docker } from "@secretlint/core/builtin/rules/docker";
import { creator as figma } from "@secretlint/core/builtin/rules/figma";
import { creator as github } from "@secretlint/core/builtin/rules/github";
import { creator as gitlab } from "@secretlint/core/builtin/rules/gitlab";
import { creator as grafana } from "@secretlint/core/builtin/rules/grafana";
import { creator as groq } from "@secretlint/core/builtin/rules/groq";
import { creator as hashicorpVault } from "@secretlint/core/builtin/rules/hashicorp-vault";
import { creator as huggingface } from "@secretlint/core/builtin/rules/huggingface";
import { creator as linear } from "@secretlint/core/builtin/rules/linear";
import { creator as notion } from "@secretlint/core/builtin/rules/notion";
import { creator as npm } from "@secretlint/core/builtin/rules/npm";
import { creator as onePassword } from "@secretlint/core/builtin/rules/1password";
import { creator as openai } from "@secretlint/core/builtin/rules/openai";
import { creator as privatekey } from "@secretlint/core/builtin/rules/privatekey";
import { creator as sendgrid } from "@secretlint/core/builtin/rules/sendgrid";
import { creator as shopify } from "@secretlint/core/builtin/rules/shopify";
import { creator as slack } from "@secretlint/core/builtin/rules/slack";
import { creator as stripe } from "@secretlint/core/builtin/rules/stripe";
import { creator as tailscale } from "@secretlint/core/builtin/rules/tailscale";
import { creator as vercel } from "@secretlint/core/builtin/rules/vercel";

export interface SecretHit {
  start: number;
  end: number;
  detector: string;
}

interface Match {
  text: string;
  range: readonly [number, number];
  captures: readonly (string | undefined)[];
  groups: Record<string, string | undefined> | undefined;
}

interface Translation {
  message: string;
}

interface Context {
  options: Record<string, never>;
  source: { content: string; ext: string; filePath: string };
  sharedOptions: Record<string, never>;
  createTranslator: () => () => Translation;
  report: (descriptor: { range: readonly [number, number] }) => void;
  ignore: () => void;
}

interface Pattern {
  pattern: RegExp;
  keywords?: readonly (string | { keyword: string })[] | undefined;
  scope?: "line" | "file" | undefined;
  when?: string | undefined;
  report: (match: Match, context: never) => void;
}

interface PatternRule {
  meta: { id: string };
  patterns?: readonly Pattern[] | undefined;
}

const rules: readonly PatternRule[] = [
  aws,
  privatekey,
  npm,
  basicauth,
  slack,
  sendgrid,
  shopify,
  stripe,
  github,
  gitlab,
  grafana,
  openai,
  anthropic,
  groq,
  huggingface,
  linear,
  notion,
  onePassword,
  databaseConnectionString,
  hashicorpVault,
  vercel,
  databricks,
  docker,
  figma,
  cloudflare,
  tailscale,
];

const RULE_ID_PREFIX = "@secretlint/secretlint-rule-";

const translation: Translation = { message: "" };

function keywordText(keyword: string | { keyword: string }) {
  return isString(keyword) ? keyword : keyword.keyword;
}

function hasKeyword(pattern: Pattern, lowered: string) {
  const keywords = pattern.keywords?.map(keywordText);

  if (
    keywords === undefined ||
    keywords.length === 0 ||
    keywords.some((keyword) => keyword === "")
  ) {
    return true;
  }

  return keywords.some((keyword) => lowered.includes(keyword.toLowerCase()));
}

function isEnabled(pattern: Pattern) {
  return pattern.when === undefined || pattern.when.startsWith("!");
}

function* linesOf(content: string) {
  let start = 0;

  while (start < content.length) {
    const newline = content.indexOf("\n", start);
    const end = newline === -1 ? content.length : newline + 1;

    yield { start, text: content.slice(start, end) };

    start = end;
  }
}

/** Finds vendor secrets, private keys and credentials in connection strings by running the rules of secretlint's recommended preset directly, as a source named `telemetry.txt`; the rules that act only on `.json` or `.p12` files, or on comments that disable the scan, never apply to text and are left out. */
export function findSecrets(content: string) {
  const hits: SecretHit[] = [];
  const lowered = content.toLowerCase();
  const whole = [{ start: 0, text: content }];

  let lines: { start: number; text: string }[] | undefined;

  for (const rule of rules) {
    const detector = rule.meta.id.replace(RULE_ID_PREFIX, "");

    const context: Context = {
      options: {},
      source: { content, ext: ".txt", filePath: "/telemetry.txt" },
      sharedOptions: {},
      createTranslator: () => () => translation,
      report: ({ range }) => {
        hits.push({ start: range[0], end: range[1], detector });
      },
      ignore: () => undefined,
    };

    for (const pattern of rule.patterns ?? []) {
      if (!isEnabled(pattern) || !hasKeyword(pattern, lowered)) {
        continue;
      }

      const texts =
        pattern.scope === "line" ? (lines ??= [...linesOf(content)]) : whole;

      for (const { start, text } of texts) {
        for (const match of text.matchAll(pattern.pattern)) {
          // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- Each rule types its context by its own options; this runner passes the same minimal context to all of them.
          const report = pattern.report as (
            match: Match,
            context: Context,
          ) => void;

          report.call(
            pattern,
            {
              text: match[0],
              range: [
                start + match.index,
                start + match.index + match[0].length,
              ],
              captures: match,
              groups: match.groups,
            },
            context,
          );
        }
      }
    }
  }

  return hits;
}
