import { expect, test } from "vitest";

import {
  CANCELLATION_INITIATORS,
  isCancellationInitiator,
} from "./initiators.ts";

test("lists the initiators a cancelled request can carry", () => {
  expect(CANCELLATION_INITIATORS).toStrictEqual([
    "user",
    "navigation",
    "unload",
    "timeout",
  ]);
});

test.for(["user", "navigation", "unload", "timeout"])(
  "accepts the %s initiator",
  (initiator) => {
    expect(isCancellationInitiator(initiator)).toBe(true);
  },
);

test.for([undefined, null, "", "abort", "User", 1])("rejects %s", (value) => {
  expect(isCancellationInitiator(value)).toBe(false);
});
