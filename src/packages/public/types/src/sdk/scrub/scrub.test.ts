import { describe, expect, test } from "vitest";

import { scrubJson, scrubString } from "./scrub.ts";

const jwt = `eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJwbGFudGVkLXVzZXIifQ.${"s".repeat(43)}`;
const stripeKey = `sk_live_${"a1".repeat(12)}`;

describe(scrubString, () => {
  test("masks cards, IBANs, signed JWTs, emails and vendor secrets", async () => {
    const scrubbed = await scrubString(
      `card 4242 4242 4242 4242 iban GB82WEST12345698765432 jwt ${jwt} mail jane@example.com key ${stripeKey}`,
    );

    expect(scrubbed).not.toMatch(
      /4242 4242|GB82WEST|eyJhbGci|jane@example|sk_live_/u,
    );

    expect(scrubbed).toContain("[REDACTED:card]");
    expect(scrubbed).toContain("[REDACTED:iban]");
    expect(scrubbed).toContain("[REDACTED:jwt]");
    expect(scrubbed).toContain("[REDACTED:email]");
  });

  test.each([
    "+14155550123",
    "(415) 555-0123",
    "415-555-0123",
    "+1 415 555 0100",
    "(415) 555-0100",
    "+44 20 7946 0958",
    "+44 7911 123 456",
  ])("masks the phone number %s", async (phone) => {
    await expect(scrubString(`call ${phone} today`)).resolves.toBe(
      "call [REDACTED:phone] today",
    );
  });

  test.each([
    "1762300000000",
    "019f4d81-128a-72a7-aaab-8b1a17471920",
    "12345678-1234-1234-1234-123456789012",
    "2026-11-26",
    "10.12.2024",
    "12-10-2024",
    "12.345.678",
    "on 31/12/2024 at 10.30",
    "order 4111111111111112 at 12.50",
    "req_01HZX ERR_429",
  ])("keeps %s", async (text) => {
    await expect(scrubString(text)).resolves.toBe(text);
  });
});

describe(scrubJson, () => {
  test("masks string leaves at any depth and values under blocked keys", async () => {
    const { value, findings } = await scrubJson({
      json: {
        message: "declined 4242 4242 4242 4242",
        password: "hunter2",
        nested: [{ token: "abc", note: "fine", contact: "jane@example.com" }],
        headers: { authorization: "Bearer xyz" },
        status: 400,
      },
    });

    expect(value).toStrictEqual({
      json: {
        message: "declined [REDACTED:card]",
        password: "[REDACTED:blocked_key]",
        nested: [
          {
            token: "[REDACTED:blocked_key]",
            note: "fine",
            contact: "[REDACTED:email]",
          },
        ],
        headers: { authorization: "[REDACTED:blocked_key]" },
        status: 400,
      },
    });

    expect(findings).toStrictEqual(
      expect.arrayContaining([
        { detector: "card", field: "message", count: 1, masked: true },
        { detector: "email", field: "contact", count: 1, masked: true },
        { detector: "blocked_key", field: "password", count: 1, masked: true },
      ]),
    );
  });

  test("masks cards held in number leaves, with or without a blocked key", async () => {
    const { value, findings } = await scrubJson({
      card: 4_111_111_111_111_111,
      token: 4_111_111_111_111_111,
      count: 42,
      paid: true,
      list: [4_242_424_242_424_242, 1_762_300_000_000],
    });

    expect(value).toStrictEqual({
      card: "[REDACTED:card]",
      token: "[REDACTED:blocked_key]",
      count: 42,
      paid: true,
      list: ["[REDACTED:card]", 1_762_300_000_000],
    });

    expect(findings).toStrictEqual(
      expect.arrayContaining([
        { detector: "card", field: "card", count: 1, masked: true },
      ]),
    );
  });

  test("does not change its input", async () => {
    const input = { message: "jane@example.com" };

    await scrubJson(input);

    expect(input).toStrictEqual({ message: "jane@example.com" });
  });
});
