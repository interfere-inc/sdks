import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

import {
  attribute,
  exceptions,
  exportedSpans,
} from "@interfere/test-utils/vitest/otlp";
import { receiver } from "@interfere/test-utils/vitest/telemetry-receiver";
import { EXCEPTION_DELIVERY_ATTRIBUTE } from "@interfere/types/sdk/exception-delivery";
import { SpanKind, context, propagation, trace } from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@opentelemetry/context-async-hooks";
import { W3CTraceContextPropagator } from "@opentelemetry/core";
import { resourceFromAttributes } from "@opentelemetry/resources";
import {
  AlwaysOffSampler,
  AlwaysOnSampler,
  InMemorySpanExporter,
  SimpleSpanProcessor,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import type { Sampler, SpanProcessor } from "@opentelemetry/sdk-trace";
import { afterEach, beforeEach, expect, test } from "vitest";

import { interfereSpanProcessors, startNodeRuntime } from "./node.js";
import type { NodeRuntimeInput } from "./node.js";
import { ServerRuntime } from "./runtime.js";

const IDENTITY = {
  "release.slug": "release-host-parity",
  "interfere.sdk.name": "@interfere/core-host",
  "interfere.sdk.version": "1.2.3",
};

const MECHANISM = { type: "manual.api.capture", handled: false };

let collector: Awaited<ReturnType<typeof receiver>>;
let runtime: ServerRuntime;
let input: NodeRuntimeInput;
let host: TracerProvider | undefined;
let manager: AsyncLocalStorageContextManager | undefined;

beforeEach(async () => {
  collector = await receiver();

  runtime = new ServerRuntime("core-host");

  input = {
    name: "core-host",
    version: "1.2.3",
    apiUrl: collector.url,
    credential: { apiKey: "core-host" },
    resourceAttributes: {
      ...IDENTITY,
      "deployment.environment.name": "production",
      "service.name": "host-app",
    },
    options: { consoleBridge: false },
    drain: false,
    logDrain: false,
    vercel: false,
    propagator: new W3CTraceContextPropagator(),
  };
});

afterEach(async () => {
  await runtime.shutdown();

  await host?.shutdown();

  host = undefined;

  manager?.disable();

  manager = undefined;

  trace.disable();

  context.disable();

  propagation.disable();

  Reflect.deleteProperty(
    globalThis,
    Symbol.for("@interfere/server-core/host-export"),
  );

  await collector.close();
});

function processorsFor(environment?: string) {
  return interfereSpanProcessors({
    apiUrl: collector.url,
    credential: { apiKey: "core-host" },
    version: "1.2.3",
    vercel: false,
    resourceAttributes: IDENTITY,
    defaultResourceAttributes: { "deployment.environment.name": environment },
  });
}

function installHost(
  processors: SpanProcessor[],
  attributes = {},
  sampler: Sampler = new AlwaysOnSampler(),
) {
  const exporter = new InMemorySpanExporter();

  host = new TracerProvider({
    sampler,
    resource: resourceFromAttributes({
      "service.name": "host-app",
      ...attributes,
    }),
    spanProcessors: [...processors, new SimpleSpanProcessor({ exporter })],
  });

  trace.setGlobalTracerProvider(host);

  manager = new AsyncLocalStorageContextManager().enable();

  context.setGlobalContextManager(manager);

  propagation.setGlobalPropagator(new W3CTraceContextPropagator());

  return { exporter, provider: host };
}

function handleRequest(provider: TracerProvider, error: Error) {
  return provider.getTracer("host").startActiveSpan(
    "GET /orders",
    {
      kind: SpanKind.SERVER,
      attributes: {
        "http.request.method": "GET",
        "http.response.status_code": 500,
        "http.route": "/orders",
      },
    },
    (span) => {
      runtime.recordException(error, MECHANISM);

      span.end();

      return span.spanContext();
    },
  );
}

async function fetchUpstream() {
  const upstream = createServer((_request, response) => {
    response.end("ok");
  }).listen(0, "127.0.0.1");

  await once(upstream, "listening");

  const { port } = upstream.address() as AddressInfo;

  await (await fetch(`http://127.0.0.1:${port}/upstream`)).text();

  upstream.close();
}

function exportedMetricNames() {
  return collector.requests
    .filter((request) => request.url.startsWith("/drain/v1/metrics"))
    .flatMap((request) => {
      const body = JSON.parse(request.body) as {
        resourceMetrics: { scopeMetrics: { metrics: { name: string }[] }[] }[];
      };

      return body.resourceMetrics
        .flatMap((resource) => resource.scopeMetrics)
        .flatMap((scope) => scope.metrics)
        .map((metric) => metric.name);
    });
}

function identity(resource: Parameters<typeof attribute>[0] = []) {
  return {
    environment: attribute(resource, "deployment.environment.name"),
    release: attribute(resource, "release.slug"),
    sdk: attribute(resource, "interfere.sdk.name"),
    service: attribute(resource, "service.name"),
    version: attribute(resource, "interfere.sdk.version"),
  };
}

function resourceKeys(exporter: InMemorySpanExporter) {
  return exporter
    .getFinishedSpans()
    .flatMap((span) => Object.keys(span.resource.attributes));
}

test("a host provider fed by interfereSpanProcessors() sends Interfere identified spans, metrics and errors only through the host", async () => {
  const { exporter: hostExporter, provider } = installHost(
    processorsFor("production"),
  );

  await runtime.register(async () => startNodeRuntime(input));

  expect(runtime.ownsTracing).toBe(false);

  const request = handleRequest(provider, new Error("inside-host"));

  runtime.recordException(new Error("outside-host"), MECHANISM);

  await fetchUpstream();

  await runtime.flush();

  await provider.forceFlush();

  const inside = exceptions(collector.requests, "inside-host");

  expect(inside.map((span) => span.spanId)).toStrictEqual([request.spanId]);
  expect(inside[0]?.name).toBe("GET /orders");

  expect(
    inside[0]?.events.map((event) =>
      attribute(event.attributes, EXCEPTION_DELIVERY_ATTRIBUTE),
    ),
  ).toStrictEqual([undefined]);

  const outside = exceptions(collector.requests, "outside-host");

  expect(outside).toHaveLength(1);

  expect(
    hostExporter.getFinishedSpans().map((span) => span.spanContext().spanId),
  ).toContain(outside[0]?.spanId);

  const identities = exportedSpans(collector.requests).map((span) =>
    identity(span.resource),
  );

  expect(identities.length).toBeGreaterThan(1);

  expect(new Set(identities.map((item) => JSON.stringify(item)))).toStrictEqual(
    new Set([
      JSON.stringify({
        environment: "production",
        release: "release-host-parity",
        sdk: "@interfere/core-host",
        service: "host-app",
        version: "1.2.3",
      }),
    ]),
  );

  expect(resourceKeys(hostExporter)).not.toContain("release.slug");

  expect(resourceKeys(hostExporter)).not.toContain("interfere.sdk.name");

  expect(resourceKeys(hostExporter)).not.toContain(
    "deployment.environment.name",
  );

  expect(exportedMetricNames()).toStrictEqual(
    expect.arrayContaining([
      "http.server.request.duration",
      "http.client.request.duration",
    ]),
  );
});

test("interfereSpanProcessors() keeps the host's own deployment environment", async () => {
  const { provider } = installHost(processorsFor("production"), {
    "deployment.environment.name": "staging",
  });

  await runtime.register(async () => startNodeRuntime(input));

  handleRequest(provider, new Error("staged"));

  await runtime.flush();

  await provider.forceFlush();

  const [span] = exceptions(collector.requests, "staged");

  expect(identity(span?.resource)).toMatchObject({
    environment: "staging",
    release: "release-host-parity",
  });
});

test("without interfereSpanProcessors() errors reach Interfere through its own exporter, with metrics and logs", async () => {
  const { exporter: hostExporter, provider } = installHost([]);

  await runtime.register(async () =>
    startNodeRuntime({ ...input, options: { consoleBridge: true } }),
  );

  expect(runtime.ownsTracing).toBe(false);

  const request = handleRequest(provider, new Error("inside-host"));

  runtime.recordException(new Error("outside-host"), MECHANISM);

  console.warn("host-mode-log");

  await fetchUpstream();

  await runtime.flush();

  const [hostSpan] = hostExporter.getFinishedSpans();

  expect(hostSpan?.events[0]?.attributes).toHaveProperty(
    EXCEPTION_DELIVERY_ATTRIBUTE,
    "interfere",
  );

  const [inside] = exceptions(collector.requests, "inside-host");

  expect(inside?.links).toMatchObject([
    { traceId: request.traceId, spanId: request.spanId },
  ]);

  const [outside] = exceptions(collector.requests, "outside-host");

  expect(outside?.parentSpanId).toBeUndefined();

  expect(identity(outside?.resource).release).toBe("release-host-parity");

  expect(exportedMetricNames()).toContain("http.client.request.duration");

  expect(
    collector.requests.some(
      (item) =>
        item.url.startsWith("/drain/v1/logs") &&
        item.body.includes("host-mode-log"),
    ),
  ).toBe(true);
});

test("interfereSpanProcessors() without a credential only correlates and leaves error delivery to Interfere's exporter", async () => {
  installHost(interfereSpanProcessors(null));

  await runtime.register(async () => startNodeRuntime(input));

  runtime.recordException(new Error("uncredentialed"), MECHANISM);

  await runtime.flush();

  expect(interfereSpanProcessors(null)).toHaveLength(1);
  expect(exceptions(collector.requests, "uncredentialed")).toHaveLength(1);
});

test("an error the host's sampler drops still reaches Interfere through its own exporter", async () => {
  const { exporter: hostExporter, provider } = installHost(
    processorsFor("production"),
    {},
    new AlwaysOffSampler(),
  );

  await runtime.register(async () => startNodeRuntime(input));

  handleRequest(provider, new Error("unsampled-host"));

  runtime.recordException(new Error("unsampled-outside"), MECHANISM);

  await runtime.flush();

  expect(hostExporter.getFinishedSpans()).toStrictEqual([]);
  expect(exceptions(collector.requests, "unsampled-host")).toHaveLength(1);
  expect(exceptions(collector.requests, "unsampled-outside")).toHaveLength(1);
});
