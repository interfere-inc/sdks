import { drainUrl } from "@interfere/constants/api";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { VERCEL_EXPORT_TIMEOUT_MS } from "@interfere/types/sdk/server-tracing";
import { getNumberFromEnv } from "@opentelemetry/core";
import {
  CompressionAlgorithm,
  OTLPExporterBase,
} from "@opentelemetry/otlp-exporter-base";
import {
  JsonTraceSerializer,
  TraceExporterMetricsHelper,
} from "@opentelemetry/otlp-transformer";
import { BatchSpanProcessor } from "@opentelemetry/sdk-trace";
import { collectorDelegate } from "#otlp-http";

import { serverCredentialHeaders } from "./credential.js";
import type { ServerCredential } from "./credential.js";
import type { ServerOptions } from "./node.js";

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
