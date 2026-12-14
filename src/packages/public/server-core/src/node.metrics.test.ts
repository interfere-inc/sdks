import { receiver } from "@interfere/test-utils/vitest/telemetry-receiver";
import { SpanKind, context, propagation, trace } from "@opentelemetry/api";
import { W3CTraceContextPropagator } from "@opentelemetry/core";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { startNodeRuntime } from "./node.js";
import type { NodeRuntimeInput } from "./node.js";
import { ServerRuntime } from "./runtime.js";

let collector: Awaited<ReturnType<typeof receiver>>;
let runtime: ServerRuntime;
let input: NodeRuntimeInput;

beforeEach(async () => {
  collector = await receiver();

  runtime = new ServerRuntime("core-metrics");

  input = {
    name: "core-metrics",
    version: "1.0.0",
    apiUrl: collector.url,
    credential: { apiKey: "core-metrics" },
    resourceAttributes: { "service.name": "metrics-test" },
    options: { consoleBridge: false },
    drain: false,
    logDrain: false,
    vercel: false,
    propagator: new W3CTraceContextPropagator(),
  };
});

afterEach(async () => {
  await runtime.shutdown();

  trace.disable();

  context.disable();

  propagation.disable();

  await collector.close();

  vi.unstubAllEnvs();
});

function exportedMetricNames() {
  return collector.requests
    .filter(
      (request) => request.url.split("?")[0]?.endsWith("/metrics") === true,
    )
    .flatMap((request) => {
      const body = JSON.parse(request.body) as {
        resourceMetrics: {
          scopeMetrics: { metrics: { name: string }[] }[];
        }[];
      };

      return body.resourceMetrics
        .flatMap((resource) => resource.scopeMetrics)
        .flatMap((scope) => scope.metrics)
        .map((metric) => metric.name);
    });
}

function handleRequest() {
  const span = trace.getTracer("test").startSpan("GET /x", {
    kind: SpanKind.SERVER,
    attributes: { "http.method": "GET", "http.status_code": 200 },
  });

  span.end();
}

test("the shared runtime exports http.server.request.duration", async () => {
  await runtime.register(async () => startNodeRuntime(input));

  handleRequest();

  await runtime.flush();

  expect(exportedMetricNames()).toContain("http.server.request.duration");
});

test("metrics are never head-sampled", async () => {
  vi.stubEnv("OTEL_TRACES_SAMPLER", "always_off");

  await runtime.register(async () => startNodeRuntime(input));

  handleRequest();

  await runtime.flush();

  expect(exportedMetricNames()).toContain("http.server.request.duration");
});

test("metrics: false exports no metrics", async () => {
  await runtime.register(async () =>
    startNodeRuntime({
      ...input,
      options: { consoleBridge: false, metrics: false },
    }),
  );

  handleRequest();

  await runtime.flush();

  expect(exportedMetricNames()).toStrictEqual([]);
});
