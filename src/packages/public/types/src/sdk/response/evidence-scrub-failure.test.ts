import { expect, test } from "vitest";

import {
  fetchResponseEvidence,
  responseErrorDetail,
  responseFailureEvidence,
} from "./evidence.ts";

const unavailable = async () => {
  await Promise.resolve();

  throw new Error("chunk failed to load");
};

test("a scrubber that fails to load keeps the status and codes and never sends the body", async () => {
  const evidence = await responseFailureEvidence(
    { code: "E_FAILED", message: "jane@example.com" },
    422,
    true,
    unavailable,
  );

  expect(evidence).toStrictEqual({
    status: "captured",
    reason: "scrub-unavailable",
    codes: ["E_FAILED"],
    applicationError: false,
  });
});

test("a scrubber that fails to load leaves the error detail out instead of rejecting", async () => {
  await expect(
    responseErrorDetail({ message: "jane@example.com" }, unavailable),
  ).resolves.toBeNull();
});

test("fetchResponseEvidence resolves when the scrubber fails to load", async () => {
  const evidence = await fetchResponseEvidence(
    Response.json({ code: "E_FAILED", message: "x" }, { status: 500 }),
    () => undefined,
    { bodies: true, load: unavailable },
  );

  expect(evidence).toMatchObject({ status: "captured", codes: ["E_FAILED"] });
  expect(evidence).not.toHaveProperty("bodyExcerpt");
});
