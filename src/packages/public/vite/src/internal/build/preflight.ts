import { preflightReleaseBinding } from "@interfere/build/release-request";
import type { Interfere } from "@interfere/javascript";
import type { ReleaseDiagnosticContext } from "@interfere/types/sdk/build-diagnostics";
import { InterfereClient } from "@interfere/javascript";
import type { Logger } from "vite";
import { PRODUCER_VERSION } from "../../version";

export function warnBuildPreflight(logger: Logger, notice: string | null) {
  if (notice) {
    logger.warn(`[interfere] ${notice}`);
  }
}

export const DIAGNOSTIC_CONTEXT: ReleaseDiagnosticContext = {
  docsUrl: "https://interfere.com/docs/sdk/vite",
};

export async function preflightViteBinding(input: {
  apiUrl: string;
  apiKey: string;
  serviceName?: string | undefined;
}) {
  const client = new InterfereClient({
    baseUrl: input.apiUrl,
    apiKey: { token: input.apiKey },
    headers: {
      "x-interfere-producer-version": PRODUCER_VERSION,
      "x-interfere-service": input.serviceName,
    },
    maxRetries: 0,
    timeoutInSeconds: 10,
  });

  return (await preflightReleaseBinding(
    client,
  )) satisfies Interfere.ReleasesConfigResponse | null;
}
