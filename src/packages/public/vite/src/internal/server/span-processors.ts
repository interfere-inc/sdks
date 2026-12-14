import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { contain } from "@interfere/server-core/contain";
import { serverCredential } from "@interfere/server-core/credential";
import { interfereSpanProcessors as coreSpanProcessors } from "@interfere/server-core/node";
import { resolveServerTracing } from "@interfere/types/sdk/server-tracing";

import { PRODUCER_VERSION } from "../../version";
import { resolveReleaseSlug } from "../release-slug";
import { readInterfereServerEnv } from "./env";

export function releaseIdentity(slug: string | null) {
  return omitUndefined({
    "interfere.sdk.name": "@interfere/vite",
    "interfere.sdk.version": PRODUCER_VERSION,
    "release.slug": slug || undefined,
  });
}

/**
 * Span processors for an OpenTelemetry provider you register yourself, such as
 * `new NodeSDK({ spanProcessors: [...interfereSpanProcessors()] })`: they link
 * each span to the Interfere browser session, record HTTP server metrics and
 * export the spans to Interfere with your release. Errors then travel on your
 * provider's spans. Without a credential only the session link is added.
 */
export function interfereSpanProcessors() {
  const input = contain("interfereSpanProcessors()", () => {
    const env = readInterfereServerEnv();
    const credential = serverCredential(env.apiKey, env.releaseToken);

    return credential
      ? {
          apiUrl: env.apiUrl,
          credential,
          version: PRODUCER_VERSION,
          vercel: resolveServerTracing({
            injected: import.meta.env.VITE_INTERFERE_SERVER_TRACING,
            platform: import.meta.env.VITE_INTERFERE_PLATFORM,
          }).vercel,
          resourceAttributes: releaseIdentity(resolveReleaseSlug().slug),
          defaultResourceAttributes: {
            "deployment.environment.name": env.nodeEnvironment,
          },
        }
      : null;
  });

  return coreSpanProcessors(input);
}
