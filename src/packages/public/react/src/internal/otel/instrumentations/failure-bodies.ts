import type { CaptureFailedRequestsOption } from "./failure-policy.js";

export function capturesResponseBodies(
  option: CaptureFailedRequestsOption | undefined,
) {
  return !(
    option !== undefined &&
    option !== true &&
    option !== false &&
    option.responseBodies === false
  );
}
