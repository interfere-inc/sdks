import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { isNonErrorException, toExceptions } from "@interfere/types/sdk/errors";
import type { NonErrorException } from "@interfere/types/sdk/errors";
import type { ErrorMechanism } from "@interfere/types/sdk/plugins/payload/errors";
import {
  EXCEPTION_DELIVERY,
  EXCEPTION_DELIVERY_ATTRIBUTE,
} from "@interfere/types/sdk/exception-delivery";
import { exceptionSpanName } from "@interfere/types/sdk/throw-site";
import {
  createUrlRedactionSpanProcessor,
  resolveUrlRedaction,
} from "@interfere/types/sdk/url-redaction";
import type { UrlRedactionPolicy } from "@interfere/types/sdk/url-redaction";
import {
  ROOT_CONTEXT,
  SpanKind,
  SpanStatusCode,
  isSpanContextValid,
  trace,
} from "@opentelemetry/api";
import type {
  Attributes,
  Context,
  Link,
  Span,
  TracerProvider,
} from "@opentelemetry/api";

import { getNumberFromEnv } from "@opentelemetry/core";

import { contain, containAsync } from "./contain.js";
import { hostExportsToInterfere } from "./host-export.js";
import {
  CAPTURE_KIND_ATTRIBUTE,
  configuredSampler,
  isExportedSpan,
} from "./sampler.js";

/** Longest span attribute or status message a managed pipeline exports. */
export const ATTRIBUTE_VALUE_LENGTH_LIMIT = 65_536;

export function configuredTraceOptions(defaultValueLengthLimit?: number) {
  const spanLimits = omitUndefined({
    attributeValueLengthLimit:
      getNumberFromEnv("OTEL_SPAN_ATTRIBUTE_VALUE_LENGTH_LIMIT") ??
      getNumberFromEnv("OTEL_ATTRIBUTE_VALUE_LENGTH_LIMIT") ??
      defaultValueLengthLimit,
    attributeCountLimit:
      getNumberFromEnv("OTEL_SPAN_ATTRIBUTE_COUNT_LIMIT") ??
      getNumberFromEnv("OTEL_ATTRIBUTE_COUNT_LIMIT"),
    linkCountLimit: getNumberFromEnv("OTEL_SPAN_LINK_COUNT_LIMIT"),
    eventCountLimit: getNumberFromEnv("OTEL_SPAN_EVENT_COUNT_LIMIT"),
    attributePerEventCountLimit: getNumberFromEnv(
      "OTEL_SPAN_ATTRIBUTE_PER_EVENT_COUNT_LIMIT",
    ),
    attributePerLinkCountLimit: getNumberFromEnv(
      "OTEL_SPAN_ATTRIBUTE_PER_LINK_COUNT_LIMIT",
    ),
  });

  return { sampler: configuredSampler(), spanLimits };
}

export interface CapturePolicy {
  urlRedaction: UrlRedactionPolicy;
  /** Capture forwarded client IPs by default; false omits them from exception events. */
  clientIp?: boolean;
}

export interface ServerPipeline {
  provider: TracerProvider;
  isolated: boolean;
  capture: CapturePolicy;
  flush: () => Promise<void>;
  shutdown: () => Promise<void>;
}

/** Whether this isolate is workerd, which settles a promise only inside the request that created it. */
export function onWorkerd() {
  return (
    "navigator" in globalThis &&
    globalThis.navigator.userAgent === "Cloudflare-Workers"
  );
}

/** Owns one adapter's initialization, error delivery and provider lifetime. */
export class ServerRuntime {
  private readonly name: string;
  private pending: Promise<void> | null = null;
  private readonly flushes = new Set<Promise<unknown>>();
  private pipeline: ServerPipeline | null = null;
  private isolatedProvider: TracerProvider | null = null;
  private policy: CapturePolicy = {
    urlRedaction: resolveUrlRedaction(),
  };

  constructor(name: string) {
    this.name = name;
  }

  /** Whether Interfere owns the process's tracer provider rather than an application-owned one. */
  get ownsTracing() {
    return this.isolatedProvider === null;
  }

  async register(start: () => Promise<ServerPipeline | null>) {
    if (this.pending) {
      // WARNING: on workerd another request may own `pending` and end before it settles; awaiting it there rejects and strands this request.
      return onWorkerd() ? undefined : this.pending;
    }

    if (this.pipeline) {
      return;
    }

    this.pending = (async () => {
      await containAsync("register()", async () => {
        const pipeline = await start();

        this.pipeline = pipeline;

        if (pipeline) {
          this.policy = pipeline.capture;
          this.isolatedProvider = pipeline.isolated ? pipeline.provider : null;
        }
      });

      this.pending = null;
    })();

    return this.pending;
  }

  configureCapture(provider: TracerProvider | null, policy: CapturePolicy) {
    this.isolatedProvider = provider;
    this.policy = policy;
  }

  async flush() {
    // WARNING: workerd settles a promise only in the request that created it; a flush there must await only its own export, never `pending` or `flushes`.
    if (onWorkerd()) {
      const { pipeline } = this;

      await containAsync("flush()", async () => pipeline?.flush());

      return;
    }

    await this.pending;

    const { pipeline } = this;

    const flushing = containAsync("flush()", async () => pipeline?.flush());

    this.flushes.add(flushing);

    try {
      await Promise.all(this.flushes);
    } finally {
      this.flushes.delete(flushing);
    }
  }

  async shutdown() {
    await this.pending;

    const { pipeline } = this;

    this.pipeline = null;
    this.isolatedProvider = null;

    await containAsync("shutdown()", async () => pipeline?.shutdown());
  }

  recordException(
    value: Error | NonErrorException,
    mechanism: ErrorMechanism,
    attributes: Attributes = {},
  ) {
    contain("captureError()", () => {
      const attrs: Attributes = {
        ...attributes,
        "interfere.exception.handled": mechanism.handled,
        "interfere.exception.mechanism": mechanism.type,
        "exception.type": isNonErrorException(value) ? value.type : value.name,
        "exception.message": isNonErrorException(value)
          ? value.value
          : value.message,
        "interfere.exception.kind": isNonErrorException(value)
          ? "non-error"
          : "error",
      };

      if (this.policy.clientIp === false) {
        delete attrs["http.request.header.x-forwarded-for"];
      }

      if (isNonErrorException(value)) {
        const serialized =
          value.serialized === undefined
            ? "undefined"
            : JSON.stringify(value.serialized);

        attrs["interfere.exception.serialized"] =
          // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Normalized string throws retain their literal value.
          typeof value.serialized === "string" ? value.serialized : serialized;
      } else {
        attrs["interfere.exception.chain"] = JSON.stringify(
          toExceptions(value, mechanism),
        );

        if (value.stack) {
          attrs["exception.stacktrace"] = value.stack;
        }
      }

      createUrlRedactionSpanProcessor(this.policy.urlRedaction).onEnd({
        attributes: {},
        events: [{ name: "exception", attributes: attrs }],
      });

      const statusMessage = String(attrs["exception.message"]).slice(
        0,
        ATTRIBUTE_VALUE_LENGTH_LIMIT,
      );

      const active = trace.getActiveSpan();

      const isolated = this.isolatedProvider;

      const hostExport = isolated !== null && hostExportsToInterfere();

      const separate = isolated !== null && !hostExport;

      const timestamp = Date.now();

      const record = (span: Span, recorded: Attributes) => {
        span.addEvent("exception", recorded, timestamp);

        if (!mechanism.handled) {
          span.setStatus({
            code: SpanStatusCode.ERROR,
            message: statusMessage,
          });
        }
      };

      if (active && isExportedSpan(active)) {
        record(
          active,
          separate
            ? {
                ...attrs,
                [EXCEPTION_DELIVERY_ATTRIBUTE]: EXCEPTION_DELIVERY.interfere,
              }
            : attrs,
        );

        if (!separate) {
          return;
        }
      }

      const start = (
        provider: TracerProvider,
        links: Link[] | undefined,
        parentContext: Context | undefined,
      ) =>
        provider.getTracer(this.name).startSpan(
          exceptionSpanName(value),
          omitUndefined({
            attributes: { [CAPTURE_KIND_ATTRIBUTE]: "exception" },
            kind: SpanKind.INTERNAL,
            links,
          }),
          parentContext,
        );

      if (isolated === null || hostExport) {
        const span = start(trace.getTracerProvider(), undefined, undefined);

        if (isolated === null || isExportedSpan(span)) {
          record(span, attrs);

          span.end();

          return;
        }

        span.end();
      }

      const parent = active?.spanContext();

      const span = start(
        isolated,
        parent && isSpanContextValid(parent)
          ? [{ context: parent }]
          : undefined,
        ROOT_CONTEXT,
      );

      record(span, attrs);

      span.end();
    });
  }
}
