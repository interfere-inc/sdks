import { describe, expect, test } from "vitest";

import {
  fetchResponseEvidence,
  readJsonResponse,
  responseBodyExcerpt,
  responseDiscriminators,
  responseErrorDetail,
  responseFailureEvidence,
  responseSkipReason,
} from "./evidence.ts";
import type { ResponseEvidence } from "./evidence.ts";

describe(responseErrorDetail, () => {
  test.each([
    ["message", { message: "Quota exceeded" }, "Quota exceeded"],
    [
      "detail",
      { detail: "Field amount is required" },
      "Field amount is required",
    ],
    ["title", { title: "Unprocessable Entity" }, "Unprocessable Entity"],
    ["a string error", { error: "invalid_grant" }, "invalid_grant"],
    ["error.message", { error: { message: "Bad key" } }, "Bad key"],
    ["errors[0].message", { errors: [{ message: "Not found" }] }, "Not found"],
  ])("reads %s", async (_name, body, detail) => {
    await expect(responseErrorDetail(body)).resolves.toBe(detail);
  });

  test("prefers message over the other fields and skips blank values", async () => {
    await expect(
      responseErrorDetail({
        message: "  ",
        detail: "Second",
        title: "Third",
      }),
    ).resolves.toBe("Second");
  });

  test("returns nothing for bodies without a message-like field", async () => {
    await expect(
      responseErrorDetail({ code: "E1", data: null }),
    ).resolves.toBeNull();

    await expect(responseErrorDetail(["message"])).resolves.toBeNull();

    await expect(responseErrorDetail("message")).resolves.toBeNull();
  });

  test("redacts before cutting to 256 characters", async () => {
    const detail = await responseErrorDetail({
      message: `user jane.doe@example.com ${"x".repeat(400)}`,
    });

    expect(detail).toHaveLength(256);
    expect(detail?.startsWith("user [REDACTED:email] x")).toBe(true);
    expect(detail?.endsWith("…")).toBe(true);
  });
});

describe(responseSkipReason, () => {
  const headers = (values: Record<string, string>) => (name: string) =>
    values[name] ?? null;

  test("reads JSON without a length only when the stream read enforces the bound", () => {
    const chunked = headers({ "content-type": "application/problem+json" });

    expect(responseSkipReason(chunked, { lengthRequired: false })).toBeNull();

    expect(responseSkipReason(chunked, { lengthRequired: true })).toBe(
      "no-content-length",
    );
  });

  test("skips declared bodies over 64 KiB and non-JSON bodies", () => {
    expect(
      responseSkipReason(
        headers({
          "content-length": String(64 * 1024 + 1),
          "content-type": "application/json",
        }),
        { lengthRequired: false },
      ),
    ).toBe("over-64KiB");

    expect(
      responseSkipReason(headers({ "content-type": "text/html" }), {
        lengthRequired: false,
      }),
    ).toBe("non-json");
  });
});

describe(readJsonResponse, () => {
  const cancelFailed = () => {
    throw new Error("clone cancellation failed");
  };

  test("parses a clone and leaves the application's body unread", async () => {
    const response = Response.json(
      { message: "Quota exceeded" },
      { status: 429 },
    );

    await expect(
      readJsonResponse(response, cancelFailed),
    ).resolves.toStrictEqual({
      body: { message: "Quota exceeded" },
    });

    expect(response.bodyUsed).toBe(false);

    await expect(response.json()).resolves.toStrictEqual({
      message: "Quota exceeded",
    });
  });

  test("stops reading past 64 KiB", async () => {
    const response = Response.json({ message: "x".repeat(64 * 1024) });

    await expect(
      readJsonResponse(response, cancelFailed),
    ).resolves.toStrictEqual({
      skipped: "over-64KiB",
    });
  });
});

describe(responseBodyExcerpt, () => {
  test("keeps an oRPC json-wrapped failure whole", async () => {
    const excerpt = await responseBodyExcerpt({
      json: {
        defined: true,
        code: "BAD_REQUEST",
        status: 400,
        message: "Phone line order cannot be retried",
        data: { orderId: "ord_1", state: "provisioned" },
      },
    });

    expect(JSON.parse(excerpt ?? "")).toStrictEqual({
      json: {
        defined: true,
        code: "BAD_REQUEST",
        status: 400,
        message: "Phone line order cannot be retried",
        data: { orderId: "ord_1", state: "provisioned" },
      },
    });
  });

  test("keeps GraphQL errors", async () => {
    await expect(
      responseBodyExcerpt({
        data: null,
        errors: [{ message: "Cannot query field", locations: [{ line: 1 }] }],
      }),
    ).resolves.toContain("Cannot query field");
  });

  test("bounds depth, width, string length and total size", async () => {
    const wide = Object.fromEntries(
      Array.from({ length: 80 }, (_unused, index) => [`k${index}`, "v"]),
    );

    expect((await responseBodyExcerpt(wide))?.match(/"k\d+"/gu)).toHaveLength(
      50,
    );

    await expect(
      responseBodyExcerpt({ list: Array.from({ length: 40 }, () => 1) }),
    ).resolves.toBe(
      `{"list":[${Array.from({ length: 20 }, () => 1).join(",")}]}`,
    );

    await expect(
      responseBodyExcerpt({
        a: { b: { c: { d: { e: { f: { g: { h: 1 } } } } } } },
      }),
    ).resolves.not.toContain('"h"');

    const long = await responseBodyExcerpt({ message: "x".repeat(1000) });

    expect(long).toBe(`{"message":"${"x".repeat(255)}…"}`);

    const big = await responseBodyExcerpt(
      Object.fromEntries(
        Array.from({ length: 50 }, (_unused, index) => [
          `k${index}`,
          "y".repeat(256),
        ]),
      ),
    );

    expect(big).toHaveLength(2048);
    expect(big?.endsWith("…")).toBe(true);
  });

  test("caps plain text", async () => {
    const text = await responseBodyExcerpt(
      `failed for jane ${"z".repeat(3000)}`,
    );

    expect(text?.startsWith("failed for jane zzz")).toBe(true);
    expect(text).toHaveLength(2048);
  });

  test("masks secrets, cards, emails and phones before the excerpt is cut", async () => {
    const jwt = `eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJwbGFudGVkLXVzZXIifQ.${"s".repeat(43)}`;

    const excerpt = await responseBodyExcerpt({
      json: {
        message: `${"p".repeat(230)} ${jwt}`,
        password: "hunter2",
        contact: "jane@example.com +14155550123",
        note: "paid with 4242 4242 4242 4242",
      },
    });

    expect(excerpt).not.toMatch(
      /hunter2|eyJhbGci|jane@example|4155550123|4242 4242|c3Vi/u,
    );

    expect(excerpt).toContain("[REDACTED:jwt]");
    expect(excerpt).toContain("[REDACTED:blocked_key]");
    expect(excerpt).toContain("[REDACTED:email]");
    expect(excerpt).toContain("[REDACTED:phone]");
    expect(excerpt).toContain("[REDACTED:card]");
  });

  test("masks emails and cards in plain text", async () => {
    await expect(
      responseBodyExcerpt(
        "failed for jane@example.com card 4242 4242 4242 4242",
      ),
    ).resolves.toBe("failed for [REDACTED:email] card [REDACTED:card]");
  });

  test("returns nothing for empty bodies", async () => {
    await expect(responseBodyExcerpt("  ")).resolves.toBeNull();

    await expect(responseBodyExcerpt(null)).resolves.toBeNull();
  });
});

describe(responseFailureEvidence, () => {
  test("adds detail and excerpt to a failed response when bodies are on", async () => {
    const evidence = await responseFailureEvidence(
      { json: { code: "BAD_REQUEST", message: "nope" } },
      400,
      true,
    );

    expect(evidence.status).toBe("captured");

    expect(evidence.bodyExcerpt).toBe(
      '{"json":{"code":"BAD_REQUEST","message":"nope"}}',
    );
  });

  test("captures an array or text body that has no discriminators", async () => {
    await expect(
      responseFailureEvidence(["a"], 500, true),
    ).resolves.toMatchObject({
      status: "captured",
      bodyExcerpt: '["a"]',
    });

    await expect(
      responseFailureEvidence("Bad gateway", 502, true),
    ).resolves.toMatchObject({
      status: "captured",
      codes: [],
      bodyExcerpt: "Bad gateway",
    });
  });

  test("never adds a body to a 2xx unless it is an application error", async () => {
    expect(
      (await responseFailureEvidence({ ok: true, message: "hi" }, 200, true))
        .bodyExcerpt,
    ).toBeUndefined();

    await expect(
      responseFailureEvidence(
        { error_code: "E_FAILED", message: "no" },
        200,
        true,
      ),
    ).resolves.toMatchObject({ applicationError: true });

    expect(
      (
        await responseFailureEvidence(
          { error_code: "E_FAILED", message: "no" },
          200,
          true,
        )
      ).bodyExcerpt,
    ).toBe('{"error_code":"E_FAILED","message":"no"}');
  });

  test("adds nothing when bodies are off", async () => {
    await expect(
      responseFailureEvidence({ code: "E1", message: "no" }, 400, false),
    ).resolves.toStrictEqual(
      responseDiscriminators({ code: "E1", message: "no" }, 400),
    );
  });
});

describe("long bodies", () => {
  test("a long JSON string and a long text body are scrubbed before they are cut", async () => {
    await expect(
      responseBodyExcerpt({ message: `jane@example.com ${"x".repeat(5000)}` }),
    ).resolves.toMatch(/^\{"message":"\[REDACTED:email\] xxx/u);

    const text = await responseBodyExcerpt(
      `jane@example.com ${"y".repeat(60_000)}`,
    );

    expect(text).toHaveLength(2048);
    expect(text?.startsWith("[REDACTED:email] yyy")).toBe(true);
  });
});

describe("text bodies", () => {
  const headers = (values: Record<string, string>) => (name: string) =>
    values[name] ?? null;

  test("are read only when bodies are on, and never HTML", () => {
    const plain = headers({ "content-type": "text/plain; charset=utf-8" });

    expect(responseSkipReason(plain, { lengthRequired: false })).toBe(
      "non-json",
    );

    expect(
      responseSkipReason(plain, { lengthRequired: false, bodies: true }),
    ).toBeNull();

    expect(
      responseSkipReason(headers({ "content-type": "text/html" }), {
        lengthRequired: false,
        bodies: true,
      }),
    ).toBe("non-json");
  });

  test("a 200 plain-text body is never read", async () => {
    const evidence: ResponseEvidence = await fetchResponseEvidence(
      new Response("all good for jane@example.com", {
        status: 200,
        headers: { "content-type": "text/plain" },
      }),
      () => undefined,
      { bodies: true },
    );

    expect(evidence).toMatchObject({ status: "skipped", reason: "non-json" });
  });

  test("fetchResponseEvidence excerpts a plain-text failure without a content-length", async () => {
    const evidence: ResponseEvidence = await fetchResponseEvidence(
      new Response("Upstream timed out for jane@example.com", {
        status: 504,
        headers: { "content-type": "text/plain" },
      }),
      () => undefined,
      { bodies: true },
    );

    expect(evidence.bodyExcerpt).toBe(
      "Upstream timed out for [REDACTED:email]",
    );
  });
});
