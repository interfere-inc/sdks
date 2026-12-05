import { HttpResponse } from "msw";
import { expect, test } from "vitest";
import { createHarness } from "./native-ingest-harness.js";

async function sendTwice(runtime: Awaited<ReturnType<typeof createHarness>>) {
  runtime.setResponse(() => HttpResponse.json({}));

  for (let sent = 0; sent < 2; sent += 1) {
    // oxlint-disable-next-line no-await-in-loop
    await fetch(`${runtime.origin}/v3/replay/upload/duplicate-session`, {
      method: "POST",
      headers: { "x-interfere-sent-at": "1000" },
      body: "same-segment",
    });
  }
}

test("two genuine sends of the same segment are both counted by default", async () => {
  const runtime = await createHarness();

  await sendTwice(runtime);

  expect(runtime.requested).toStrictEqual([
    "/v3/replay/upload/duplicate-session",
    "/v3/replay/upload/duplicate-session",
  ]);

  expect(runtime.received).toHaveLength(2);
  expect(runtime.received[1]?.body).toStrictEqual(runtime.received[0]?.body);
});

test("collapseTransportResends counts a byte-identical same-stamp repeat once", async () => {
  const runtime = await createHarness({ collapseTransportResends: true });

  await sendTwice(runtime);

  expect(runtime.requested).toStrictEqual([
    "/v3/replay/upload/duplicate-session",
  ]);

  expect(runtime.received).toHaveLength(1);
});
