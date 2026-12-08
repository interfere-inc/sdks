import { HttpResponse, http } from "msw";
import { expect, test, vi } from "vitest";

import { fetchesSettled, worker } from "../../test/msw.js";
import { makeTracker, teardownLifecycle } from "./lifecycle.fixture.js";

test("the lifecycle request barrier waits for an outstanding response", async () => {
  const arrived = Promise.withResolvers<undefined>();
  const response = Promise.withResolvers<undefined>();

  worker.use(
    http.post("https://lifecycle.invalid/v3/session", async () => {
      arrived.resolve(undefined);

      await response.promise;

      return HttpResponse.json({ ok: true });
    }),
  );

  const tracker = makeTracker();

  tracker.start();

  await arrived.promise;

  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  let finished = false;

  const barrier = (async () => {
    await fetchesSettled();

    finished = true;
  })();

  try {
    await vi.advanceTimersByTimeAsync(50);

    expect(finished).toBe(false);
  } finally {
    response.resolve(undefined);

    vi.useRealTimers();

    await barrier;

    await teardownLifecycle();
  }

  expect(finished).toBe(true);
});
