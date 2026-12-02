import { expect, test } from "vitest";

import { isBlockedFileOrigin } from "./origin.js";

test.each([
  ["file:", false, true],
  ["file:", true, false],
  ["http:", false, false],
  ["https:", false, false],
  ["tauri:", false, false],
  ["capacitor:", false, false],
  ["app:", false, false],
])(
  "on a %s page with force-enable %s the SDK is blocked: %s",
  (protocol, forceEnabled, expected) => {
    expect(isBlockedFileOrigin(forceEnabled, { protocol })).toBe(expected);
  },
);

test("is not blocked without a location", () => {
  expect(isBlockedFileOrigin(false, undefined)).toBe(false);
});

test("reads the current page by default", () => {
  expect(isBlockedFileOrigin(false)).toBe(false);
});
