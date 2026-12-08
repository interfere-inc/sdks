import { afterEach, beforeEach, describe, expect, test } from "vitest";
import { fetchesSettled } from "../../test/msw.js";
import {
  FP_HASH,
  SOURCE,
  identifies,
  identifiesArrived,
  identifySessionBody,
  sessionsArrived,
  setupLifecycle,
  started,
  teardownLifecycle,
} from "./lifecycle.fixture.js";

beforeEach(setupLifecycle);

afterEach(teardownLifecycle);

describe("A01 identify request contract", () => {
  test("posts sessionId, deviceId, fpHash and the identify params to /v3/session/identify", async () => {
    expect.hasAssertions();

    const tracker = await started();

    tracker.startDeviceIdentity();

    await sessionsArrived(2);

    await fetchesSettled();

    await tracker.identify({
      avatar: "https://example.com/a.png",
      company: { tier: "Enterprise" },
      email: "jane@example.com",
      identifier: "user-a01",
      name: "Jane",
      source: SOURCE,
      traits: { plan: "pro" },
    });

    await identifiesArrived(1);

    expect(identifies()[0]).toStrictEqual({
      avatar: "https://example.com/a.png",
      company: { tier: "Enterprise" },
      deviceId: tracker.getDeviceId(),
      email: "jane@example.com",
      fpHash: FP_HASH,
      identifier: "user-a01",
      name: "Jane",
      sessionId: tracker.sessionId(),
      source: SOURCE,
      traits: { plan: "pro" },
    });
  });
});

describe("A71 identify request contract", () => {
  test("the identify body parses with the server's identify shape and omits an unknown country", async () => {
    expect.hasAssertions();

    const tracker = await started();

    tracker.startDeviceIdentity();

    await tracker.identify({
      email: "jane@example.com",
      identifier: "user_a71",
      company: { tier: "Enterprise" },
      source: { name: "Clerk", type: "clerk" },
    });

    await identifiesArrived(1);

    expect(identifySessionBody.safeParse(identifies()[0]).success).toBe(true);
    expect(identifies()[0]).not.toHaveProperty("country");
  });
});
