import { drainUrl } from "@interfere/constants/api";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { correlationSpanProcessor } from "@interfere/types/sdk/correlation-span-processor";
import { VERCEL_EXPORT_TIMEOUT_MS } from "@interfere/types/sdk/server-tracing";
import type { Attributes, Meter } from "@opentelemetry/api";
import { getNumberFromEnv } from "@opentelemetry/core";
import {
  CompressionAlgorithm,
  OTLPExporterBase,
} from "@opentelemetry/otlp-exporter-base";
import {
  JsonTraceSerializer,
  TraceExporterMetricsHelper,
} from "@opentelemetry/otlp-transformer";
import { resourceFromAttributes } from "@opentelemetry/resources";
import type { Resource } from "@opentelemetry/resources";
import { BatchSpanProcessor } from "@opentelemetry/sdk-trace";
import type {
  ReadableSpan,
  SpanExporter,
  SpanProcessor,
} from "@opentelemetry/sdk-trace";
import { collectorDelegate } from "#otlp-http";

import { containSpanProcessor } from "./contained-span-processor.js";
import { serverCredentialHeaders } from "./credential.js";
import type { ServerCredential } from "./credential.js";
import { hostMeter, markHostExport } from "./host-export.js";
import { httpServerMetricsProcessor } from "./http-metrics.js";
import type { ServerOptions } from "./node.js";

export interface InterfereTraceProcessorInput {
  apiUrl: string;
  credential: ServerCredential;
  version: string;
  vercel: boolean;
  compression?: ServerOptions["compression"];
}

function traceExporter(input: InterfereTraceProcessorInput) {
  return new OTLPExporterBase(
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
        timeoutMillis: input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 65_000,
        url: drainUrl(input.apiUrl, "traces"),
      },
      JsonTraceSerializer,
      TraceExporterMetricsHelper,
    ),
  ) satisfies SpanExporter;
}

function batchProcessor(
  input: InterfereTraceProcessorInput,
  exporter: SpanExporter,
) {
  return new BatchSpanProcessor(
    omitUndefined({
      exporter,
      exportTimeoutMillis: input.vercel ? VERCEL_EXPORT_TIMEOUT_MS : 70_000,
      maxExportBatchSize: getNumberFromEnv("OTEL_BSP_MAX_EXPORT_BATCH_SIZE"),
      maxQueueSize: getNumberFromEnv("OTEL_BSP_MAX_QUEUE_SIZE"),
      scheduledDelayMillis: getNumberFromEnv("OTEL_BSP_SCHEDULE_DELAY"),
    }),
  );
}

/** A batching span processor that exports spans to Interfere's trace drain with the server credential. */
export function interfereTraceProcessor(input: InterfereTraceProcessorInput) {
  return batchProcessor(input, traceExporter(input));
}

function withResource(span: ReadableSpan, resource: Resource) {
  const copy: ReadableSpan = {
    name: span.name,
    kind: span.kind,
    spanContext: () => span.spanContext(),
    startTime: span.startTime,
    endTime: span.endTime,
    status: span.status,
    attributes: span.attributes,
    links: span.links,
    events: span.events,
    duration: span.duration,
    ended: span.ended,
    resource,
    instrumentationScope: span.instrumentationScope,
    droppedAttributesCount: span.droppedAttributesCount,
    droppedEventsCount: span.droppedEventsCount,
    droppedLinksCount: span.droppedLinksCount,
  };

  return span.parentSpanContext
    ? { ...copy, parentSpanContext: span.parentSpanContext }
    : copy;
}

function identifiedExporter(
  exporter: SpanExporter,
  owned: Attributes,
  defaults: Attributes,
) {
  const merged = new WeakMap<Resource, Resource>();

  function identify(resource: Resource) {
    let identified = merged.get(resource);

    if (!identified) {
      identified = resourceFromAttributes(
        { ...defaults, ...resource.attributes, ...owned },
        omitUndefined({ schemaUrl: resource.schemaUrl }),
      );

      merged.set(resource, identified);
    }

    return identified;
  }

  return {
    export: (spans, done) => {
      exporter.export(
        spans.map((span) => withResource(span, identify(span.resource))),
        done,
      );
    },
    forceFlush: async () => exporter.forceFlush?.(),
    shutdown: async () => exporter.shutdown(),
  } satisfies SpanExporter;
}

export interface InterfereSpanProcessorsInput extends InterfereTraceProcessorInput {
  /** Resource attributes Interfere stamps on every exported span, such as `release.slug`. */
  resourceAttributes: Attributes;
  /** Resource attributes stamped only where the provider's resource lacks them, such as `deployment.environment.name`. */
  defaultResourceAttributes: Attributes;
}

function hostServerMetricsProcessor() {
  let bound: { meter: Meter; processor: SpanProcessor } | null = null;

  return {
    forceFlush: async () => {
      await Promise.resolve();
    },
    onEnd(span) {
      const meter = hostMeter();

      if (meter === null) {
        return;
      }

      if (bound?.meter !== meter) {
        bound = { meter, processor: httpServerMetricsProcessor(meter) };
      }

      bound.processor.onEnd(span);
    },
    onStart: () => null,
    shutdown: async () => {
      await Promise.resolve();
    },
  } satisfies SpanProcessor;
}

/**
 * Span processors for an application-owned OpenTelemetry provider: session
 * correlation, HTTP server metrics once `register()` runs, and export to
 * Interfere with its release identity merged into each exported span's
 * resource. The provider's own exporters see its spans unchanged. With `null`
 * input (no credential) only correlation is added.
 */
export function interfereSpanProcessors(
  input: InterfereSpanProcessorsInput | null,
) {
  const correlation: SpanProcessor = correlationSpanProcessor();

  if (input === null) {
    return [correlation];
  }

  markHostExport();

  return [
    correlation,
    containSpanProcessor(hostServerMetricsProcessor()),
    batchProcessor(
      input,
      identifiedExporter(
        traceExporter(input),
        input.resourceAttributes,
        input.defaultResourceAttributes,
      ),
    ),
  ];
}
