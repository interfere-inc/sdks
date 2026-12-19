import { createLogger } from "../../../util/log.js";

const log = createLogger("replay");

const MAX_RECORDER_FAULTS = 10;

// oxlint-disable-next-line anti-slop/no-unknown-parameters -- rrweb fault callbacks carry arbitrary thrown values, including DOMExceptions from other realms.
function isBrowserApiRejection(error: unknown) {
  return Object.prototype.toString.call(error) === "[object DOMException]";
}

/** Counts rrweb faults, ignoring browser API rejections, and calls `onLimit` once when the tenth one arrives. */
export function createRecorderFaults(onLimit: (detail: string) => void) {
  let count = 0;

  return {
    get count() {
      return count;
    },

    // oxlint-disable-next-line anti-slop/no-unknown-parameters -- rrweb fault callbacks can carry arbitrary thrown values, which are logged without assuming Error instances.
    handle: (error: unknown) => {
      if (isBrowserApiRejection(error)) {
        log.debug(
          "recorder passed through a browser API rejection: %s",
          error instanceof Error ? error.name : "DOMException",
        );

        return;
      }

      count += 1;

      if (count > MAX_RECORDER_FAULTS) {
        return;
      }

      const detail =
        error instanceof Error ? error.constructor.name : "UnknownError";

      log.warn("recorder fault: %s", detail);

      if (count === MAX_RECORDER_FAULTS) {
        log.warn("replay halted after %d recorder faults", MAX_RECORDER_FAULTS);

        onLimit(detail);
      }
    },
  };
}
