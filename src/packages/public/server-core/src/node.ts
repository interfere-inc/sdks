import { canFlush, withinFlushBudget } from "./flush.js";
import { drainUrl } from "@interfere/constants/api";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { correlationSpanProcessor } from "@interfere/types/sdk/correlation-span-processor";
import { VERCEL_EXPORT_TIMEOUT_MS } from "@interfere/types/sdk/server-tracing";
import {
  createUrlRedactionSpanProcessor,
  resolveUrlRedaction,
} from "@interfere/types/sdk/url-redaction";
import type { UrlRedactionOption } from "@interfere/types/sdk/url-redaction";
import type { TracingOwnership } from "@interfere/types/sdk/remote-config/tracing-ownership";
import {
  SeverityNumber,
  context,
  logs,
  metrics,
  propagation,
  trace,
} from "@opentelemetry/api";
import type {
  TracerProvider as ApiTracerProvider,
  Attributes,
  TextMapPropagator,
} from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@opentelemetry/context-async-hooks";
import { getNumberFromEnv } from "@opentelemetry/core";
import {
  AggregationTemporalityPreference,
  OTLPMetricExporterBase,
} from "@opentelemetry/exporter-metrics-otlp-http";
import {
  JsonLogsSerializer,
  JsonMetricsSerializer,
  JsonTraceSerializer,
  LogsExporterMetricsHelper,
  MetricsExporterMetricsHelper,
  TraceExporterMetricsHelper,
} from "@opentelemetry/otlp-transformer";
import { collectorDelegate } from "#otlp-http";
import {
  CompressionAlgorithm,
  OTLPExporterBase,
} from "@opentelemetry/otlp-exporter-base";
import { resourceFromAttributes } from "@opentelemetry/resources";
import {
  BatchLogRecordProcessor,
  LoggerProvider,
} from "@opentelemetry/sdk-logs";
import type { LogRecordProcessor } from "@opentelemetry/sdk-logs";
import {
  MeterProvider,
  PeriodicExportingMetricReader,
} from "@opentelemetry/sdk-metrics";
import {
  AlwaysOnSampler,
  BatchSpanProcessor,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import type {
  IdGenerator,
  Sampler,
  SpanLimits,
  SpanProcessor,
} from "@opentelemetry/sdk-trace";

import { bridgeConsoleToOtel } from "./console-bridge.js";
import { serverCredentialHeaders } from "./credential.js";
import type { ServerCredential } from "./credential.js";
import { containSpanProcessor } from "./contained-span-processor.js";
import { contain } from "./contain.js";
import { installFetchErrorEvidence } from "./fetch-error-evidence.js";
import {
  httpServerMetricsProcessor,
  installHttpClientMetrics,
} from "./http-metrics.js";
import {
  EXISTING_PROPAGATOR_WARNING,
  EXISTING_PROVIDER_WARNING,
  providerServiceName,
  registeredLoggerProvider,
  registeredTracerProvider,
  resolveTracingMode,
} from "./ownership.js";
import {
  ATTRIBUTE_VALUE_LENGTH_LIMIT,
  configuredTraceOptions,
} from "./runtime.js";
import type { ServerPipeline } from "./runtime.js";
import { exceptionSampler, metricsRecordingSampler } from "./sampler.js";

export interface ServerOptions {
  /** Forward console calls at or above the selected level. Defaults to debug. */
  consoleBridge?: boolean | { level?: "debug" | "info" | "warn" | "error" };
  /** Deliver exceptions through Interfere or the application provider. Defaults to Interfere. */
  errors?: "interfere" | "host";
  /** Privacy controls applied before captured telemetry is exported. */
  privacy?: {
    urls?: UrlRedactionOption;
    /** Capture forwarded client IPs with server errors. Defaults to true. */
    clientIp?: boolean;
  };
  /** Adopt an existing application provider by default; otherwise manage one. */
  tracing?: TracingOwnership | "auto";
  /** Export HTTP server and client request duration metrics. Defaults to true. */
  metrics?: boolean;
  /** OTLP compression. Defaults to none. */
  compression?: "gzip" | "none";
  _internalAdditionalSpanProcessors?: SpanProcessor[];
  _internalAdditionalLogRecordProcessors?: LogRecordProcessor[];
}

export interface ManagedTracingInput {
  resourceAttributes: Attributes;
  spanProcessors: SpanProcessor[];
  sampler: Sampler | undefined;
  spanLimits: SpanLimits;
}

export interface NodeRuntimeInput {
  name: string;
  version: string;
  apiUrl: string;
  credential: ServerCredential;
  resourceAttributes: Attributes;
  options: ServerOptions;
  drain: boolean;
  logDrain: boolean;
  vercel: boolean;
  propagator: TextMapPropagator;
  idGenerator?: IdGenerator;
  registerPlatform?: (input: ManagedTracingInput) => Promise<ApiTracerProvider>;
  /** When requests is true the callback owns outbound request instrumentation, which records http.client.request.duration to meterProvider. */
  instrument?: (
    provider: ApiTracerProvider,
    resource: ReturnType<typeof resourceFromAttributes>,
    requests: boolean,
    meterProvider: MeterProvider | undefined,
  ) => Pick<ServerPipeline, "flush" | "shutdown">;
}

export interface InterfereTraceProcessorInput {
  apiUrl: string;
  credential: ServerCredential;
  version: string;
  vercel: boolean;
  compression?: ServerOptions["compression"];
}

/** A batching span processor that exports spans to Interfere's trace drain with the server credential. */
export function interfereTraceProcessor(input: InterfereTraceProcessorInput) {
  const timeout = input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 65_000;

  return new BatchSpanProcessor(
    omitUndefined({
      exporter: new OTLPExporterBase(
        collectorDelegate(
          "traces",
          {
            headers: {
              ...serverCredentialHeaders(input.credential),
              "x-interfere-producer-version": input.version,
            },
            compression:
              input.compression === "gzip"
                ? CompressionAlgorithm.GZIP
                : CompressionAlgorithm.NONE,
            timeoutMillis: timeout,
            url: drainUrl(input.apiUrl, "traces"),
          },
          JsonTraceSerializer,
          TraceExporterMetricsHelper,
        ),
      ),
      exportTimeoutMillis: input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 70_000,
      maxExportBatchSize: getNumberFromEnv("OTEL_BSP_MAX_EXPORT_BATCH_SIZE"),
      maxQueueSize: getNumberFromEnv("OTEL_BSP_MAX_QUEUE_SIZE"),
      scheduledDelayMillis: getNumberFromEnv("OTEL_BSP_SCHEDULE_DELAY"),
    }),
  );
}

/** Builds the owned server pipeline; framework hooks supply only platform registration and request instrumentation. */
export async function startNodeRuntime(input: NodeRuntimeInput) {
  const { options, resourceAttributes } = input;
  const mode = resolveTracingMode(options.tracing);
  const existing = mode === "managed" ? registeredTracerProvider() : null;
  const ownsTracing = mode === "managed" && existing === null;
  const drain = input.drain && ownsTracing;
  const resource = resourceFromAttributes(resourceAttributes);
  const urlRedaction = resolveUrlRedaction(options.privacy?.urls);
  const attemptTimeout = input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 65_000;
  const batchTimeout = input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 70_000;
  const flushTimeout = input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 75_000;

  const headers = {
    ...serverCredentialHeaders(input.credential),
    "x-interfere-producer-version": input.version,
  };

  const compression =
    options.compression === "gzip"
      ? CompressionAlgorithm.GZIP
      : CompressionAlgorithm.NONE;

  const meterProvider =
    ownsTracing && options.metrics !== false
      ? new MeterProvider({
          resource,
          readers: [
            new PeriodicExportingMetricReader({
              exporter: new OTLPMetricExporterBase(
                collectorDelegate(
                  "metrics",
                  {
                    headers,
                    compression,
                    url: drainUrl(input.apiUrl, "metrics"),
                  },
                  JsonMetricsSerializer,
                  MetricsExporterMetricsHelper,
                ),
                {
                  temporalityPreference: AggregationTemporalityPreference.DELTA,
                },
              ),
              exportIntervalMillis: 30_000,
            }),
          ],
        })
      : undefined;

  const { sampler: headSampler, spanLimits } = configuredTraceOptions(
    ATTRIBUTE_VALUE_LENGTH_LIMIT,
  );

  const spanProcessors: SpanProcessor[] = [
    containSpanProcessor(createUrlRedactionSpanProcessor(urlRedaction)),
    correlationSpanProcessor(),
    ...(meterProvider
      ? [
          containSpanProcessor(
            httpServerMetricsProcessor(
              meterProvider.getMeter("@interfere/server-core"),
            ),
          ),
        ]
      : []),
    ...(drain
      ? []
      : [
          interfereTraceProcessor({
            apiUrl: input.apiUrl,
            credential: input.credential,
            version: input.version,
            vercel: input.vercel,
            compression: options.compression,
          }),
        ]),
    // oxlint-disable-next-line eslint/no-underscore-dangle -- Published option that other @interfere packages pass across versions.
    ...(options._internalAdditionalSpanProcessors ?? []),
  ];

  const sampler = exceptionSampler(
    meterProvider ? metricsRecordingSampler(headSampler) : headSampler,
  );

  let provider: ApiTracerProvider;
  let ownedProvider: TracerProvider | undefined;
  let loggerProvider: LoggerProvider | undefined;
  let ownsPropagator = false;
  let contextManager: AsyncLocalStorageContextManager | undefined;
  let instrumentation: Pick<ServerPipeline, "flush" | "shutdown"> | undefined;
  let restoreConsole: (() => void) | undefined;
  let restoreFetch: (() => void) | null | undefined;
  let stopClientMetrics: (() => void) | undefined;

  async function shutdown() {
    restoreConsole?.();

    restoreFetch?.();

    stopClientMetrics?.();

    await instrumentation?.shutdown();

    if (meterProvider && metrics.getMeterProvider() === meterProvider) {
      metrics.disable();
    }

    if (ownedProvider && registeredTracerProvider() === ownedProvider) {
      trace.disable();
    }

    if (ownsPropagator) {
      propagation.disable();
    }

    if (contextManager) {
      context.disable();

      contextManager.disable();
    }

    if (loggerProvider && logs.getLoggerProvider() === loggerProvider) {
      logs.disable();
    }

    await Promise.all([
      ownedProvider?.shutdown(),
      loggerProvider?.shutdown(),
      meterProvider?.shutdown(),
    ]);
  }

  try {
    if (!ownsTracing) {
      if (existing) {
        console.warn(EXISTING_PROVIDER_WARNING);
      }

      const hostService = providerServiceName(registeredTracerProvider());
      const interfereService = resourceAttributes["service.name"];

      if (hostService && hostService !== interfereService) {
        console.warn(
          `[interfere] Your OpenTelemetry provider names this service "${hostService}", but Interfere names it "${String(interfereService)}", so its traces and Interfere's errors and releases appear as two services. Set Interfere's serviceName to "${hostService}".`,
        );
      }

      ownedProvider = new TracerProvider(
        omitUndefined({
          resource,
          idGenerator: input.idGenerator,
          sampler: new AlwaysOnSampler(),
          spanLimits,
          spanProcessors,
        }),
      );

      provider = ownedProvider;
    } else if (input.registerPlatform && (drain || input.vercel)) {
      provider = await input.registerPlatform({
        resourceAttributes,
        spanProcessors,
        sampler,
        spanLimits,
      });

      ownsPropagator = false;
    } else {
      const nodeProvider = new TracerProvider(
        omitUndefined({
          resource,
          idGenerator: input.idGenerator,
          sampler,
          spanLimits,
          spanProcessors,
        }),
      );

      ownedProvider = nodeProvider;

      provider = nodeProvider;

      ownsPropagator = propagation.setGlobalPropagator(input.propagator);

      if (!ownsPropagator) {
        console.warn(EXISTING_PROPAGATOR_WARNING);
      }

      const manager = new AsyncLocalStorageContextManager().enable();

      if (context.setGlobalContextManager(manager)) {
        contextManager = manager;
      } else {
        manager.disable();
      }

      trace.setGlobalTracerProvider(nodeProvider);
    }

    const hostLogger =
      !ownsTracing && mode === "application"
        ? registeredLoggerProvider()
        : null;

    const bridgeTarget = input.logDrain
      ? logs
      : (hostLogger ??
        (loggerProvider = new LoggerProvider({
          resource,
          processors: [
            new BatchLogRecordProcessor({
              exportTimeoutMillis: batchTimeout,
              exporter: new OTLPExporterBase(
                collectorDelegate(
                  "logs",
                  {
                    headers,
                    compression,
                    timeoutMillis: attemptTimeout,
                    url: drainUrl(input.apiUrl, "logs"),
                  },
                  JsonLogsSerializer,
                  LogsExporterMetricsHelper,
                ),
              ),
            }),
            // oxlint-disable-next-line eslint/no-underscore-dangle -- Published option that other @interfere packages pass across versions.
            ...(options._internalAdditionalLogRecordProcessors ?? []),
          ],
        })));

    if (ownsTracing && loggerProvider) {
      logs.setGlobalLoggerProvider(loggerProvider);
    }

    if (ownsTracing) {
      const requests = ownsPropagator && !drain;

      if (meterProvider) {
        metrics.setGlobalMeterProvider(meterProvider);

        if (!(input.instrument && requests)) {
          const apiOrigin = URL.canParse(input.apiUrl)
            ? new URL(input.apiUrl).origin
            : undefined;

          stopClientMetrics = installHttpClientMetrics(
            meterProvider.getMeter("@interfere/server-core"),
            {
              ignore: (url) =>
                apiOrigin !== undefined && url.startsWith(apiOrigin),
            },
          );
        }
      }

      instrumentation = input.instrument?.(
        provider,
        resource,
        requests,
        meterProvider,
      );

      restoreFetch = contain("fetch error evidence", installFetchErrorEvidence);
    }

    if (!input.logDrain && options.consoleBridge !== false) {
      const level =
        options.consoleBridge !== undefined && options.consoleBridge !== true
          ? (options.consoleBridge.level ?? "debug")
          : "debug";

      restoreConsole = bridgeConsoleToOtel(
        bridgeTarget,
        {
          debug: SeverityNumber.DEBUG,
          info: SeverityNumber.INFO,
          warn: SeverityNumber.WARN,
          error: SeverityNumber.ERROR,
        }[level],
        `${input.name}/console`,
      );
    }

    return {
      mode,
      provider,
      isolated: !ownsTracing,
      capture: {
        errors: options.errors ?? "interfere",
        recordOnHostSpan: mode === "application",
        urlRedaction,
        clientIp: options.privacy?.clientIp !== false,
      },
      flush: async () => {
        await withinFlushBudget(
          flushTimeout,
          Promise.all([
            canFlush(provider)
              ? provider.forceFlush({ timeoutMillis: flushTimeout })
              : undefined,
            loggerProvider?.forceFlush({ timeoutMillis: flushTimeout }),
            meterProvider?.forceFlush({ timeoutMillis: flushTimeout }),
            instrumentation?.flush(),
          ]),
        );
      },
      shutdown,
    } satisfies ServerPipeline;
  } catch (error) {
    await shutdown();

    throw error;
  }
}
