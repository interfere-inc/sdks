import { MECHANISM_TYPE } from "@interfere/types/sdk/errors";

import { contain, containAsync } from "@interfere/server-core/contain";

import { flushServerTelemetry } from "../exporters/server-flush.js";
import { captureError } from "./capture.js";

/** The first argument Next.js passes to `console.error` when a task given to `after()` fails; it reports these failures nowhere else. */
export const AFTER_FAILURE_MESSAGES = [
  "An error occurred in a function passed to `after()`:",
  "A promise passed to `after()` rejected:",
] as const;

let installed = false;

function isAfterFailure(args: unknown[]) {
  const [message] = args;

  return AFTER_FAILURE_MESSAGES.some((known) => known === message);
}

/** Captures `after()` task failures from the log line Next.js writes for them; returns a function that removes the hook. */
export function captureAfterFailures() {
  if (installed) {
    return () => undefined;
  }

  installed = true;

  const original = console.error;

  console.error = (...args: unknown[]) => {
    original.apply(console, args);

    contain("after() failure capture", () => {
      if (!isAfterFailure(args)) {
        return;
      }

      captureError(args[1], undefined, {
        mechanism: { handled: false, type: MECHANISM_TYPE.nextjs.after },
      });

      void containAsync("after() failure flush", flushServerTelemetry);
    });
  };

  return () => {
    console.error = original;

    installed = false;
  };
}
