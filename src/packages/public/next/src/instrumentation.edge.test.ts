import assert from "node:assert/strict";
import { HttpResponse, http } from "msw";
import { delivered, network, requests } from "../test/edge/network.fixture";
import { setInjectedConfiguration } from "@interfere/test-config/injected-configuration";
/* oxlint-disable typescript/no-unsafe-assignment */
import { SERVER_TRACING_GLOBAL } from "@interfere/types/sdk/server-tracing";
import { EXCEPTION_DELIVERY_ATTRIBUTE } from "@interfere/types/sdk/exception-delivery";
import type { ProxyTracerProvider } from "@opentelemetry/api";
import { context, trace } from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@interfere/server-core/otel/context-async-hooks";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
} from "@interfere/server-core/otel/sdk/trace/processing";
import { TracerProvider } from "@interfere/server-core/otel/sdk/trace/provider";
import type { MockInstance } from "vitest";
import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";

let registration: MockInstance<typeof trace.setGlobalTracerProvider>;

beforeAll(async () => {
  await import("./instrumentation.edge.js");

  await import("./internal/server/exporters/server-flush.js");
});

beforeEach(() => {
  vi.resetModules();

  trace.disable();

  registration = vi.spyOn(trace, "setGlobalTracerProvider");

  vi.stubEnv("INTERFERE_API_KEY", "interfere_pk_test");

  vi.stubEnv("INTERFERE_API_URL", "https://edge.invalid");

  vi.stubEnv("INTERFERE_ENVIRONMENT", "preview");

  vi.stubEnv("NEXT_PUBLIC_INTERFERE_FORCE_ENABLE", "");

  setInjectedConfiguration(SERVER_TRACING_GLOBAL, undefined);

  vi.spyOn(console, "warn");

  vi.spyOn(console, "info");

  network.use(
    http.post(
      "https://edge.invalid/drain/v1/traces",
      () => new HttpResponse(null, { status: 204 }),
    ),
  );
});

afterEach(async () => {
  try {
    const providers = registration.mock.calls.flatMap(([provider]) =>
      provider instanceof TracerProvider ? [provider] : [],
    );

    await Promise.all(providers.map(async (provider) => provider.shutdown()));

    for (const request of requests) {
      assert.equal(request.method, "POST");

      assert.equal(request.url, "https://edge.invalid/drain/v1/traces");

      assert.equal(request.headers.get("x-api-key"), "interfere_pk_test");

      assert.equal(request.headers.get("x-interfere-public-key"), null);
    }
  } finally {
    trace.disable();

    vi.unstubAllGlobals();

    vi.unstubAllEnvs();

    vi.restoreAllMocks();
  }
});

test("leaves the global tracer non-recording without a workspace API key", async () => {
  vi.stubEnv("INTERFERE_API_KEY", "");

  const { register } = await import("./instrumentation.edge.js");

  await expect(register()).resolves.toBeUndefined();

  const span = trace.getTracer("edge-test").startSpan("no-key");

  expect(span.isRecording()).toBe(false);

  span.end();

  expect(registration).not.toHaveBeenCalled();
  expect(requests).toStrictEqual([]);
  expect(console.warn).not.toHaveBeenCalled();
});

test("sends the workspace API key without a public key header", async () => {
  const { register } = await import("./instrumentation.edge.js");

  const { flushServerTelemetry } =
    await import("./internal/server/exporters/server-flush.js");

  await register();

  const span = trace.getTracer("edge-test").startSpan("api-key-only");

  span.addEvent("exception", { "exception.message": "api key only" });

  span.end();

  await flushServerTelemetry();

  await delivered();

  expect(
    requests.map((request) => [
      request.headers.get("x-api-key"),
      request.headers.get("x-interfere-public-key"),
    ]),
  ).toStrictEqual([["interfere_pk_test", null]]);
});

test("keeps one registered provider and the original service across repeated calls", async () => {
  const { register } = await import("./instrumentation.edge.js");

  const { flushServerTelemetry } =
    await import("./internal/server/exporters/server-flush.js");

  await register({ serviceName: "first-service" });

  const tracer = trace.getTracer("edge-test");

  await register({ serviceName: "ignored-service" });

  expect(trace.getTracer("edge-test")).toBe(tracer);
  expect(registration).toHaveBeenCalledTimes(1);

  const span = tracer.startSpan("after-second-register");

  expect(span.isRecording()).toBe(true);

  span.end();

  await flushServerTelemetry();

  await delivered();

  expect(requests).toHaveLength(1);

  await expect(requests[0]?.json()).resolves.toMatchObject({
    resourceSpans: [
      {
        resource: {
          attributes: expect.arrayContaining([
            { key: "service.name", value: { stringValue: "first-service" } },
          ]),
        },
      },
    ],
  });
});

test("exports Edge spans directly even when drain mode is configured", async () => {
  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "drain");

  setInjectedConfiguration("__INTERFERE_FORCE_ENABLE__", true);

  const { register } = await import("./instrumentation.edge.js");

  const { flushServerTelemetry } =
    await import("./internal/server/exporters/server-flush.js");

  await register();

  const span = trace.getTracer("edge-test").startSpan("drain-no-export");

  expect(span.isRecording()).toBe(true);

  span.addEvent("exception", { "exception.message": "retained locally" });

  span.end();

  await flushServerTelemetry();

  await delivered();

  expect(registration.mock.results[0]?.value).toBe(true);
  expect(requests).toHaveLength(1);
});

test("resolves and warns once when a registration step throws", async () => {
  const failure = new Error("injected registration failure");

  const { register } = await import("./instrumentation.edge.js");

  await expect(
    register(
      Object.defineProperty({}, "serviceName", {
        get() {
          throw failure;
        },
      }),
    ),
  ).resolves.toBeUndefined();

  expect(registration).not.toHaveBeenCalled();

  expect(console.warn).toHaveBeenCalledWith(
    expect.stringContaining("[interfere] register() failed"),
    failure,
  );
});

test("a provider registered first stays global, warns once and Interfere captures errors through its isolated provider", async () => {
  vi.stubEnv("OTEL_TRACES_SAMPLER", "always_off");

  const foreign = new TracerProvider();

  expect(trace.setGlobalTracerProvider(foreign)).toBe(true);

  registration.mockClear();

  const { onRequestError, register } =
    await import("./instrumentation.edge.js");

  await expect(register()).resolves.toBeUndefined();

  expect(registration).not.toHaveBeenCalled();

  // oxlint-disable-next-line typescript/no-deprecated -- OTel 1.x exposes the registered provider through its proxy delegate.
  const provider = trace.getTracerProvider() as ProxyTracerProvider;

  expect(provider.getDelegate()).toBe(foreign);

  await onRequestError(
    new Error("edge-application-error"),
    { method: "GET", path: "/" },
    { routerKind: "App Router", routePath: "/", routeType: "render" },
  );

  await delivered();

  expect(requests).toHaveLength(1);

  await expect(requests[0]?.text()).resolves.toContain(
    "edge-application-error",
  );

  expect(
    vi
      .mocked(console.warn)
      .mock.calls.filter(([message]) =>
        String(message).includes("interfereSpanProcessors()"),
      ),
  ).toHaveLength(1);

  await foreign.shutdown();
});

test("an application provider registered first gets the error on its span and Interfere delivers a marked linked copy", async () => {
  const exporter = new InMemorySpanExporter();

  const application = new TracerProvider({
    spanProcessors: [new SimpleSpanProcessor({ exporter })],
  });

  trace.setGlobalTracerProvider(application);

  registration.mockClear();

  context.setGlobalContextManager(
    new AsyncLocalStorageContextManager().enable(),
  );

  const { onRequestError, register } =
    await import("./instrumentation.edge.js");

  await expect(register()).resolves.toBeUndefined();

  const spanContext = await trace
    .getTracer("edge-application")
    .startActiveSpan("host-render", async (span) => {
      await onRequestError(
        new Error("edge-application-span-error"),
        { method: "GET", path: "/" },
        { routerKind: "App Router", routePath: "/", routeType: "render" },
      );

      const current = span.spanContext();

      span.end();

      return current;
    });

  context.disable();

  await delivered();

  expect(requests).toHaveLength(1);

  const body = await requests[0]?.text();

  expect(body).toContain("edge-application-span-error");
  expect(body).toContain(spanContext.traceId);
  expect(body).toContain(spanContext.spanId);

  expect(exporter.getFinishedSpans()[0]?.events[0]?.attributes).toMatchObject({
    "exception.message": "edge-application-span-error",
    [EXCEPTION_DELIVERY_ATTRIBUTE]: "interfere",
  });

  await application.shutdown();
});
