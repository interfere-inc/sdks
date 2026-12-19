import { InterfereClient } from "@interfere/javascript";

import { fetchIngest } from "../internal/ingest-backoff/ingest-backoff.js";

export function createIngestClient(
  target: InterfereClient.Options,
  fetcher?: typeof globalThis.fetch,
) {
  return new InterfereClient({
    ...target,
    maxRetries: 0,
    timeoutInSeconds: 10,
    fetch: Object.assign(
      async (
        input: Parameters<typeof fetch>[0],
        init?: Parameters<typeof fetch>[1],
      ) =>
        fetchIngest(input, async () =>
          (fetcher ?? globalThis.fetch)(input, {
            ...init,
            credentials: "omit",
            keepalive: true,
          }),
        ),
      fetcher ?? globalThis.fetch,
    ),
  });
}
