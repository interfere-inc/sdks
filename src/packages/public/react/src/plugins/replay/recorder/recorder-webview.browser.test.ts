import { EventType, IncrementalSource } from "@rrweb/types";
import type { eventWithTime } from "@rrweb/types";

import { expect, onTestFinished, test, vi } from "vitest";

import { toRecordOptions } from "../config.js";
import { startReplayRecorder } from "./recorder.js";

test("records a mutation made after the recorder starts", async () => {
  const events: eventWithTime[] = [];
  const onFault = vi.fn<Parameters<typeof startReplayRecorder>[0]["onFault"]>();

  const recorder = await startReplayRecorder({
    onEvent: (event) => events.push(event),
    onFault,
    onMutationStorm: onFault,
    recordOptions: toRecordOptions({}),
  });

  const marker = document.createElement("p");

  onTestFinished(() => {
    recorder?.stop();

    marker.remove();
  });

  marker.textContent = "webview mutation";

  document.body.append(marker);

  await vi.waitUntil(() =>
    events.some(
      (event) =>
        event.type === EventType.IncrementalSnapshot &&
        event.data.source === IncrementalSource.Mutation &&
        JSON.stringify(event.data.adds).includes("webview mutation"),
    ),
  );

  expect(onFault).not.toHaveBeenCalled();
});
