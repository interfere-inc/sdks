import { SpanKind } from "@opentelemetry/api";
import type { Attributes, Meter } from "@opentelemetry/api";
import { subscribe, unsubscribe } from "node:diagnostics_channel";
import type { ReadableSpan, SpanProcessor } from "@opentelemetry/sdk-trace";

import { contain } from "./contain.js";

const DURATION_BUCKETS = [
  0.005, 0.01, 0.025, 0.05, 0.075, 0.1, 0.25, 0.5, 0.75, 1, 2.5, 5, 7.5, 10,
];

const KNOWN_METHODS = new Set([
  "CONNECT",
  "DELETE",
  "GET",
  "HEAD",
  "OPTIONS",
  "PATCH",
  "POST",
  "PUT",
  "TRACE",
]);

function durationHistogram(meter: Meter, name: string, description: string) {
  return meter.createHistogram(name, {
    description,
    unit: "s",
    advice: { explicitBucketBoundaries: DURATION_BUCKETS },
  });
}

function normalizeMethod(method: string) {
  const upper = method.toUpperCase();

  return KNOWN_METHODS.has(upper) ? upper : "_OTHER";
}

function scheme(url: string | null) {
  if (url === null) {
    return null;
  }

  const protocol = URL.canParse(url) ? new URL(url).protocol : "";

  return protocol === "http:" || protocol === "https:"
    ? protocol.slice(0, -1)
    : null;
}

function stringAttribute(span: ReadableSpan, ...keys: string[]) {
  for (const key of keys) {
    const value = span.attributes[key];

    if (value !== undefined && !Array.isArray(value) && value !== "") {
      // oxlint-disable-next-line typescript/no-base-to-string -- Array attribute values are excluded by the condition above.
      return String(value);
    }
  }

  return null;
}

function numberAttribute(span: ReadableSpan, ...keys: string[]) {
  for (const key of keys) {
    const value = Number(span.attributes[key]);

    if (Number.isInteger(value) && value >= 100 && value < 600) {
      return value;
    }
  }

  return null;
}

function recordable(
  attributes: Record<string, string | number | null | undefined>,
) {
  return Object.fromEntries(
    Object.entries(attributes).filter(
      ([, value]) => value !== undefined && value !== null,
    ),
  ) as Attributes;
}

function clientErrorType(error: UndiciError | undefined) {
  if (error?.code !== undefined && error.code !== "") {
    return error.code;
  }

  if (error?.name !== undefined && error.name !== "") {
    return error.name;
  }

  return "Error";
}

/**
 * Records http.server.request.duration from finished SERVER spans, following
 * https://opentelemetry.io/docs/specs/semconv/http/http-metrics/#metric-httpserverrequestduration.
 * Route-less spans are recorded without http.route; raw paths are never attributes.
 */
export function httpServerMetricsProcessor(meter: Meter) {
  const histogram = durationHistogram(
    meter,
    "http.server.request.duration",
    "Duration of HTTP server requests.",
  );

  return {
    forceFlush: async () => {
      await Promise.resolve();
    },
    onEnd(span) {
      if (span.kind !== SpanKind.SERVER) {
        return;
      }

      const method = stringAttribute(
        span,
        "http.request.method",
        "http.method",
      );

      if (method === null) {
        return;
      }

      const status = numberAttribute(
        span,
        "http.response.status_code",
        "http.status_code",
      );

      const errorType =
        stringAttribute(span, "error.type") ??
        (status !== null && status >= 500 ? String(status) : null);

      histogram.record(
        span.duration[0] + span.duration[1] / 1e9,
        recordable({
          "http.request.method": normalizeMethod(method),
          "http.response.status_code": status,
          "http.route": stringAttribute(span, "http.route"),
          "url.scheme":
            stringAttribute(span, "url.scheme") ??
            scheme(stringAttribute(span, "url.full", "http.url")),
          "error.type": errorType,
        }),
      );
    },
    onStart: () => null,
    shutdown: async () => {
      await Promise.resolve();
    },
  } satisfies SpanProcessor;
}

export interface UndiciRequest {
  method?: string;
  origin?: string | URL;
  path?: string;
  headers?: string[] | string;
  addHeader?: (name: string, value: string) => void;
}

interface UndiciError {
  code?: string;
  name?: string;
}

interface UndiciMessage {
  request: UndiciRequest;
  response?: { statusCode?: number };
  error?: UndiciError;
}

interface Pending {
  start: number;
  attributes: Record<string, string | number | undefined>;
}

// oxlint-disable-next-line anti-slop/no-unknown-parameters -- diagnostics_channel publishes untyped messages; this is the boundary that narrows them.
export function parseMessage(message: unknown) {
  return message instanceof Object &&
    "request" in message &&
    message.request instanceof Object
    ? // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- undici documents this message shape for its request channels.
      (message as UndiciMessage)
    : null;
}

/**
 * Records http.client.request.duration for Node's fetch, following
 * https://opentelemetry.io/docs/specs/semconv/http/http-metrics/#metric-httpclientrequestduration.
 * It listens to undici's diagnostics channels and, unlike request instrumentation, never creates spans or touches headers.
 */
export function installHttpClientMetrics(
  meter: Meter,
  options: { ignore?: (url: string) => boolean } = {},
) {
  const histogram = durationHistogram(
    meter,
    "http.client.request.duration",
    "Duration of outbound HTTP requests.",
  );

  const pending = new WeakMap<UndiciRequest, Pending>();

  function onCreate({ request }: UndiciMessage) {
    if (request.method === "CONNECT" || request.origin === undefined) {
      return;
    }

    const url = `${request.origin.toString()}${request.path ?? ""}`;

    if (!URL.canParse(url) || options.ignore?.(url)) {
      return;
    }

    const parsed = new URL(url);

    const urlScheme = parsed.protocol.slice(0, -1);

    const port = parsed.port || (urlScheme === "https" ? "443" : "80");

    pending.set(request, {
      start: performance.now(),
      attributes: {
        "http.request.method": normalizeMethod(request.method ?? "GET"),
        "server.address": parsed.hostname,
        "server.port": Number(port),
        "url.scheme": urlScheme,
      },
    });
  }

  function onHeaders({ request, response }: UndiciMessage) {
    const entry = pending.get(request);

    const status = response?.statusCode;

    if (!entry || status === undefined) {
      return;
    }

    entry.attributes["http.response.status_code"] = status;

    if (status >= 400) {
      entry.attributes["error.type"] = String(status);
    }
  }

  function finish(request: UndiciRequest, errorType?: string) {
    const entry = pending.get(request);

    if (!entry) {
      return;
    }

    pending.delete(request);

    if (errorType !== undefined) {
      entry.attributes["error.type"] = errorType;
    }

    histogram.record(
      (performance.now() - entry.start) / 1000,
      recordable(entry.attributes),
    );
  }

  function onDone({ request }: UndiciMessage) {
    finish(request);
  }

  function onError({ request, error }: UndiciMessage) {
    finish(request, clientErrorType(error));
  }

  const channels = [
    ["undici:request:create", onCreate],
    ["undici:request:headers", onHeaders],
    ["undici:request:trailers", onDone],
    ["undici:request:error", onError],
  ] as const;

  const contained = channels.map(
    ([name, handler]) =>
      [
        name,
        // oxlint-disable-next-line anti-slop/no-unknown-parameters -- diagnostics_channel publishes untyped messages; parseMessage narrows them.
        (message: unknown) =>
          contain("HTTP client metrics", () => {
            const parsed = parseMessage(message);

            if (parsed) {
              handler(parsed);
            }
          }),
      ] as const,
  );

  for (const [name, handler] of contained) {
    subscribe(name, handler);
  }

  return () => {
    for (const [name, handler] of contained) {
      unsubscribe(name, handler);
    }
  };
}
