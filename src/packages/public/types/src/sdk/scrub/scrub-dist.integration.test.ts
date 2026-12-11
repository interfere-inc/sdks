import { execFileSync } from "node:child_process";
import { beforeAll, expect, test } from "vitest";

function inPlainNode(script: string) {
  return execFileSync(process.execPath, ["--input-type=module", "-e", script], {
    encoding: "utf8",
  }).trim();
}

const dist = (path: string) =>
  JSON.stringify(new URL(`../../../dist/sdk/${path}`, import.meta.url).href);

const outputs = { scrubber: "", evidence: "" };

beforeAll(() => {
  outputs.scrubber = inPlainNode(
    `const m = await import(${dist("scrub/scrub.mjs")}); console.log(await m.scrubString("mail jane@example.com card 4242 4242 4242 4242"));`,
  );

  outputs.evidence = inPlainNode(
    `const m = await import(${dist("response/evidence.mjs")}); console.log(await m.responseErrorDetail({ message: "jane@example.com is not allowed" }));`,
  );
});

test("the built scrubber loads and masks under plain Node ESM", () => {
  expect(outputs.scrubber).toBe("mail [REDACTED:email] card [REDACTED:card]");
});

test("the built response evidence keeps its scrubbed error detail under plain Node ESM", () => {
  expect(outputs.evidence).toBe("[REDACTED:email] is not allowed");
});
