// oxlint-disable-next-line typescript/triple-slash-reference
/// <reference path="../../vite-env.d.ts" />
import { drainUrl } from "@interfere/constants/api";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { installGlobalHandlers } from "@interfere/server-core/global-handlers";
import { startNodeRuntime } from "@interfere/server-core/node";
import { serverCredential } from "@interfere/server-core/credential";
import { resolveLogSourcingMode } from "@interfere/types/sdk/log-sourcing";
import { resolveServerTracing } from "@interfere/types/sdk/server-tracing";
import { getStringFromEnv } from "@interfere/server-core/otel/core/environment";
import {
  CompositePropagator,
  W3CBaggagePropagator,
  W3CTraceContextPropagator,
} from "@interfere/server-core/otel/core/propagation";
import { registerInstrumentations } from "@interfere/server-core/otel/instrumentation";
import { defaultServiceName } from "@interfere/server-core/otel/resources";

import { outboundInstrumentations } from "#outbound-instrumentation";

import { PRODUCER_VERSION } from "../../version";
import { captureError } from "./capture";
import { resolveReleaseSlug } from "../release-slug";
import { readInterfereServerEnv } from "./env";
import { FreshnessStampingPropagator } from "./freshness-propagator";
import { RequestPropagation } from "./request/propagation";
import type { ServerInstrumentationOptions } from "./instrumentation-options";
import { ensureRemoteConfig } from "./remote-config";
import { runtime } from "./runtime";

function resolveServiceName(opts: ServerInstrumentationOptions) {
  return (
    opts.serviceName ||
    getStringFromEnv("OTEL_SERVICE_NAME") ||
    import.meta.env.VITE_INTERFERE_SERVICE_NAME ||
    defaultServiceName()
  );
}

/** Flushes Interfere's server providers within the platform export budget. */
export async function flush() {
  await runtime.flush();
}

/** Initializes one Node server runtime; concurrent callers share startup and failures never reject. */
export async function register(opts: ServerInstrumentationOptions = {}) {
  await runtime.register(async () => {
    const env = readInterfereServerEnv();

    const credential = serverCredential(env.apiKey, env.releaseToken);

    if (!credential) {
      return null;
    }

    const { slug } = resolveReleaseSlug();

    if (!slug) {
      console.warn(
        "[interfere] No commit SHA available; server spans will ship without `release.slug`. Set `INTERFERE_SOURCE_ID` (or any of `VERCEL_GIT_COMMIT_SHA`, `GITHUB_SHA`) on the runtime env.",
      );
    }

    const tracing = resolveServerTracing({
      injected: import.meta.env.VITE_INTERFERE_SERVER_TRACING,
      platform: import.meta.env.VITE_INTERFERE_PLATFORM,
    });

    const serviceName = resolveServiceName(opts);

    const requestPropagation = new RequestPropagation(
      new CompositePropagator({
        propagators: [
          new W3CTraceContextPropagator(),
          new FreshnessStampingPropagator(),
          new W3CBaggagePropagator(),
        ],
      }),
      opts.propagateContextUrls ?? [],
    );

    const ignoreUrls = [
      ...(["traces", "logs", "metrics"] as const).map((signal) =>
        drainUrl(env.apiUrl, signal),
      ),
      `${env.apiUrl}/v3/config`,
      ...(opts.ignoreUrls ?? []),
    ];

    const pipeline = await startNodeRuntime({
      name: "@interfere/vite",
      version: PRODUCER_VERSION,
      apiUrl: env.apiUrl,
      credential,
      options: opts,
      drain: tracing.mode === "drain",
      logDrain:
        resolveLogSourcingMode(import.meta.env.VITE_INTERFERE_LOG_SOURCING) ===
        "drain",
      vercel: tracing.vercel,
      propagator: requestPropagation,
      resourceAttributes: omitUndefined({
        "deployment.environment.name": env.nodeEnvironment,
        "interfere.sdk.name": "@interfere/vite",
        "interfere.sdk.version": PRODUCER_VERSION,
        "service.name": serviceName,
        "service.namespace": opts.serviceNamespace,
        "telemetry.sdk.language": "nodejs",
        "release.slug": slug || undefined,
      }),
      instrument: (tracerProvider, _resource, requests, meterProvider) => {
        const stop = requests
          ? registerInstrumentations(
              omitUndefined({
                tracerProvider,
                meterProvider,
                instrumentations: outboundInstrumentations(
                  ignoreUrls,
                  requestPropagation,
                ),
              }),
            )
          : undefined;

        return {
          flush: async () => {
            await Promise.resolve();
          },
          shutdown: async () => {
            stop?.();

            await Promise.resolve();
          },
        };
      },
    });

    installGlobalHandlers({
      captureUncaughtException: opts.captureUncaughtException ?? true,
      captureUnhandledRejection: opts.captureUnhandledRejection ?? true,
      capture: (error, mechanism) => {
        captureError(error, { mechanism });
      },
      flush,
    });

    return pipeline;
  });

  await ensureRemoteConfig({
    serviceName: resolveServiceName(opts),
    serviceNamespace: opts.serviceNamespace,
  });
}
