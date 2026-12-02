import { describe, expect, test } from "vitest";

import { normalizeThrown, uncaughtException } from "./uncaught.js";

describe("synthetic exceptions from global handlers", () => {
  test("a rejected string carries a string stack with no SDK frames", () => {
    expect.assertions(3);

    const { exception, synthetic } = normalizeThrown("timeout");

    expect(synthetic).toBe(true);
    expect(exception).toBeInstanceOf(Error);
    expect(exception).toHaveProperty("stack", "Error: timeout");
  });

  test("a message-only error event carries a string stack with no SDK frames", () => {
    expect.assertions(2);

    const result = uncaughtException(
      { column: 1, line: 1, message: "boom", source: "app.js" },
      undefined,
    );

    expect(result?.synthetic).toBe(true);
    expect(result?.exception).toHaveProperty("stack", "Error: boom");
  });

  test("a real Error and an Error nested in a rejection keep their own stack", () => {
    expect.assertions(3);

    const real = new Error("real");
    const nested = normalizeThrown({ cause: real });

    expect(normalizeThrown(real).exception).toBe(real);
    expect(nested.exception).toBe(real);
    expect(real.stack).toMatch(/uncaught\.test/u);
  });
});
