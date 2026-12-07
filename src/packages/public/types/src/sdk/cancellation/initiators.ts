export const CANCELLATION_INITIATORS = [
  "user",
  "navigation",
  "unload",
  "timeout",
] as const;

export type CancellationInitiator = (typeof CANCELLATION_INITIATORS)[number];

export function isCancellationInitiator(
  value: unknown,
): value is CancellationInitiator {
  return CANCELLATION_INITIATORS.some((initiator) => initiator === value);
}
