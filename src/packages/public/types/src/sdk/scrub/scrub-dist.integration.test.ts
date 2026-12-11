import { execFileSync } from "node:child_process";
import { beforeAll, expect, test } from "vitest";

function inPlainNode(script: string) {
  return execFileSync(process.execPath, ["--input-type=module", "-e", script], {
    encoding: "utf8",
  }).trim();
}

const dist = (path: string) =>
  JSON.stringify(new URL(`../../../dist/sdk/${path}`, import.meta.url).href);

const outputs = { scrubber: "", validators: "", evidence: "" };

beforeAll(() => {
  outputs.scrubber = inPlainNode(
    `const m = await import(${dist("scrub/scrub.mjs")}); console.log(await m.scrubString("mail jane@example.com card 4242 4242 4242 4242"));`,
  );

  outputs.validators = inPlainNode(
    `const m = await import(${dist("scrub/scrub.mjs")}); console.log(await m.scrubString("iban GB82WEST12345698765432 span de12f0a9b8c7d6e5f4a3b2c1d0e9f8a7 call 415-555-0123"));`,
  );

  outputs.evidence = inPlainNode(
    `const m = await import(${dist("response/evidence.mjs")}); console.log(await m.responseErrorDetail({ message: "jane@example.com is not allowed" }));`,
  );
});

test("the built scrubber loads and masks under plain Node ESM", () => {
  expect(outputs.scrubber).toBe("mail [REDACTED:email] card [REDACTED:card]");
});

test("the built scrubber checks IBAN and phone candidates under plain Node ESM", () => {
  expect(outputs.validators).toBe(
    "iban [REDACTED:iban] span de12f0a9b8c7d6e5f4a3b2c1d0e9f8a7 call [REDACTED:phone]",
  );
});

test("the built response evidence keeps its scrubbed error detail under plain Node ESM", () => {
  expect(outputs.evidence).toBe("[REDACTED:email] is not allowed");
});
