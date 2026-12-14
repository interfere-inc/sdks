import { ROOT_CONTEXT, SpanKind } from "@opentelemetry/api";
import {
  AggregationTemporality,
  InMemoryMetricExporter,
  MeterProvider,
  PeriodicExportingMetricReader,
} from "@opentelemetry/sdk-metrics";
import type { HistogramMetricData } from "@opentelemetry/sdk-metrics";
import { SamplingDecision, TracerProvider } from "@opentelemetry/sdk-trace";
import { createServer } from "node:http";
import type { Server } from "node:http";
import { afterEach, beforeEach, expect, test } from "vitest";

import {
  httpServerMetricsProcessor,
  installHttpClientMetrics,
} from "./http-metrics.js";
import { metricsRecordingSampler } from "./sampler.js";

let exporter: InMemoryMetricExporter;
let reader: PeriodicExportingMetricReader;
let meterProvider: MeterProvider;
let tracerProvider: TracerProvider | undefined;
let server: Server | undefined;
let uninstall: (() => void) | undefined;

beforeEach(() => {
  exporter = new InMemoryMetricExporter(AggregationTemporality.DELTA);

  reader = new PeriodicExportingMetricReader({
    exporter,
    exportIntervalMillis: 3_600_000,
  });

  meterProvider = new MeterProvider({ readers: [reader] });
});

afterEach(async () => {
  uninstall?.();

  uninstall = undefined;

  await tracerProvider?.shutdown();

  tracerProvider = undefined;

  await new Promise<void>((resolve) => {
    if (server) {
      server.close(() => {
        resolve();
      });
    } else {
      resolve();
    }
  });

  server = undefined;

  await meterProvider.shutdown();
});

async function histograms(name: string) {
  await meterProvider.forceFlush();

  return exporter
    .getMetrics()
    .flatMap((batch) => batch.scopeMetrics)
    .flatMap((scope) => scope.metrics)
    .filter((metric) => metric.descriptor.name === name)
    .map((metric) => metric as HistogramMetricData);
}

async function points(name: string) {
  return (await histograms(name)).flatMap((metric) => metric.dataPoints);
}

function serverSpan(
  attributes: Record<string, string | number | boolean>,
  kind: SpanKind = SpanKind.SERVER,
) {
  tracerProvider = new TracerProvider({
    spanProcessors: [
      httpServerMetricsProcessor(meterProvider.getMeter("server-metrics")),
    ],
  });

  const span = tracerProvider.getTracer("test").startSpan("GET /anything", {
    kind,
    attributes,
  });

  span.end();
}

test("server spans record http.server.request.duration in seconds with the spec buckets", async () => {
  serverSpan({ "http.method": "GET", "http.status_code": 200 });

  const [metric] = await histograms("http.server.request.duration");

  expect(metric?.descriptor.unit).toBe("s");

  expect(metric?.dataPoints[0]?.value.buckets.boundaries).toStrictEqual([
    0.005, 0.01, 0.025, 0.05, 0.075, 0.1, 0.25, 0.5, 0.75, 1, 2.5, 5, 7.5, 10,
  ]);

  expect(metric?.dataPoints).toHaveLength(1);
  expect(metric?.dataPoints[0]?.value.count).toBe(1);
});

test("server metrics carry only method, status, route and scheme and never the raw path", async () => {
  serverSpan({
    "http.method": "GET",
    "http.status_code": 200,
    "http.route": "/blog/[slug]",
    "http.target": "/blog/secret-slug?token=abc",
    "url.path": "/blog/secret-slug",
    "url.full": "https://example.com/blog/secret-slug?token=abc",
  });

  const [point] = await points("http.server.request.duration");

  expect(point?.attributes).toStrictEqual({
    "http.request.method": "GET",
    "http.response.status_code": 200,
    "http.route": "/blog/[slug]",
    "url.scheme": "https",
  });
});

test("current semantic convention attribute names are read as well as the legacy ones", async () => {
  serverSpan({
    "http.request.method": "POST",
    "http.response.status_code": 201,
  });

  const [point] = await points("http.server.request.duration");

  expect(point?.attributes).toStrictEqual({
    "http.request.method": "POST",
    "http.response.status_code": 201,
  });
});

test("unknown methods collapse to _OTHER so cardinality stays bounded", async () => {
  serverSpan({ "http.method": "BREW", "http.status_code": 200 });

  const [point] = await points("http.server.request.duration");

  expect(point?.attributes["http.request.method"]).toBe("_OTHER");
});

test("server errors carry error.type", async () => {
  serverSpan({ "http.method": "GET", "http.status_code": 503 });

  const [point] = await points("http.server.request.duration");

  expect(point?.attributes["error.type"]).toBe("503");
});

test("spans that are not server requests record nothing", async () => {
  serverSpan(
    { "http.method": "GET", "http.status_code": 200 },
    SpanKind.CLIENT,
  );

  await expect(points("http.server.request.duration")).resolves.toStrictEqual(
    [],
  );
});

test("server spans without a method record nothing", async () => {
  serverSpan({ "next.span_type": "BaseServer.handleRequest" });

  await expect(points("http.server.request.duration")).resolves.toStrictEqual(
    [],
  );
});

async function listen(
  handler: Parameters<typeof createServer>[1] = (_request, response) => {
    response.end("ok");
  },
) {
  const created = createServer(handler);

  server = created;

  await new Promise<void>((resolve) => {
    created.listen(0, "127.0.0.1", resolve);
  });

  const address = created.address();

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Node returns a string for Unix sockets; this test requires a TCP listener.
  if (address === null || typeof address === "string") {
    throw new Error("server did not bind");
  }

  return address.port;
}

test("outbound fetches record http.client.request.duration with server address and port but no path", async () => {
  const port = await listen();

  uninstall = installHttpClientMetrics(
    meterProvider.getMeter("client-metrics"),
  );

  const response = await fetch(`http://127.0.0.1:${port}/users/42?token=abc`);

  await response.text();

  const [metric] = await histograms("http.client.request.duration");

  expect(metric?.descriptor.unit).toBe("s");

  expect(metric?.dataPoints[0]?.value.buckets.boundaries).toStrictEqual([
    0.005, 0.01, 0.025, 0.05, 0.075, 0.1, 0.25, 0.5, 0.75, 1, 2.5, 5, 7.5, 10,
  ]);

  expect(metric?.dataPoints).toHaveLength(1);

  expect(metric?.dataPoints[0]?.attributes).toStrictEqual({
    "http.request.method": "GET",
    "http.response.status_code": 200,
    "server.address": "127.0.0.1",
    "server.port": port,
    "url.scheme": "http",
  });
});

test("failed outbound fetches record error.type", async () => {
  const port = await listen((request) => {
    request.socket.destroy();
  });

  uninstall = installHttpClientMetrics(
    meterProvider.getMeter("client-metrics"),
  );

  await expect(fetch(`http://127.0.0.1:${port}/`)).rejects.toThrow(
    "fetch failed",
  );

  const [point] = await points("http.client.request.duration");

  expect(point?.attributes["error.type"]).toStrictEqual(expect.any(String));
  expect(point?.attributes["http.response.status_code"]).toBeUndefined();
});

test("ignored URLs and 4xx or 5xx statuses are handled per the spec", async () => {
  const port = await listen((_request, response) => {
    response.statusCode = 502;

    response.end("bad");
  });

  uninstall = installHttpClientMetrics(
    meterProvider.getMeter("client-metrics"),
    { ignore: (url) => url.includes("/ignored") },
  );

  await (await fetch(`http://127.0.0.1:${port}/ignored`)).text();

  await (await fetch(`http://127.0.0.1:${port}/kept`)).text();

  const [point, ...rest] = await points("http.client.request.duration");

  expect(rest).toStrictEqual([]);
  expect(point?.value.count).toBe(1);
  expect(point?.attributes["error.type"]).toBe("502");
});

test("uninstalling stops recording", async () => {
  const port = await listen();

  const stop = installHttpClientMetrics(
    meterProvider.getMeter("client-metrics"),
  );

  stop();

  await (await fetch(`http://127.0.0.1:${port}/`)).text();

  await expect(points("http.client.request.duration")).resolves.toStrictEqual(
    [],
  );
});

test("the metrics sampler keeps request spans recording when head sampling drops them", () => {
  const dropAll = {
    shouldSample: () => ({ decision: SamplingDecision.NOT_RECORD }),
    toString: () => "drop",
  };

  const sampler = metricsRecordingSampler(dropAll);

  const decide = (kind: SpanKind) =>
    sampler.shouldSample(ROOT_CONTEXT, "0".repeat(32), "span", kind, {}, [])
      .decision;

  expect(decide(SpanKind.SERVER)).toBe(SamplingDecision.RECORD);
  expect(decide(SpanKind.INTERNAL)).toBe(SamplingDecision.NOT_RECORD);
});

test("the metrics sampler leaves sampled spans sampled", () => {
  const keepAll = {
    shouldSample: () => ({ decision: SamplingDecision.RECORD_AND_SAMPLED }),
    toString: () => "keep",
  };

  expect(
    metricsRecordingSampler(keepAll).shouldSample(
      ROOT_CONTEXT,
      "0".repeat(32),
      "span",
      SpanKind.SERVER,
      {},
      [],
    ).decision,
  ).toBe(SamplingDecision.RECORD_AND_SAMPLED);
});
