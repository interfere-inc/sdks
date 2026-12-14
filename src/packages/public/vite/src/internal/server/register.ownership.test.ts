import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { receiver } from "@interfere/test-utils/vitest/telemetry-receiver";
import {
  attribute,
  exceptions,
  exportedSpans,
} from "@interfere/test-utils/vitest/otlp";
import { EXCEPTION_DELIVERY_ATTRIBUTE } from "@interfere/types/sdk/exception-delivery";

import { context, logs, metrics, propagation, trace } from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@interfere/server-core/otel/context-async-hooks";
import { W3CTraceContextPropagator } from "@interfere/server-core/otel/core/propagation";
import { UndiciInstrumentation } from "@interfere/server-core/otel/instrumentation-undici";
import {
  InMemoryLogRecordExporter,
  LoggerProvider,
  SimpleLogRecordProcessor,
} from "@interfere/server-core/otel/sdk/logs";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
} from "@interfere/server-core/otel/sdk/trace/processing";
import type { SpanProcessor } from "@interfere/server-core/otel/sdk/trace/processing";
import { TracerProvider } from "@interfere/server-core/otel/sdk/trace/provider";
import { setImmediate } from "node:timers/promises";
import {
  afterAll,
  afterEach,
  beforeAll,
  beforeEach,
  expect,
  test,
  vi,
} from "vitest";
import type { MockInstance } from "vitest";

await import("./register");

await import("./capture");

await import("./runtime");

let collector: Awaited<ReturnType<typeof receiver>>;

let register: (typeof import("./register"))["register"];

let captureError: (typeof import("./capture"))["captureError"];

let interfereSpanProcessors: (typeof import("./span-processors"))["interfereSpanProcessors"];

let registerProvider: MockInstance<typeof trace.setGlobalTracerProvider>;

let registerLogger: MockInstance<typeof logs.setGlobalLoggerProvider>;

let registerMeter: MockInstance<typeof metrics.setGlobalMeterProvider>;

let registerInstrumentation: MockInstance<
  typeof UndiciInstrumentation.prototype.setTracerProvider
>;

let warn: MockInstance<Console["warn"]>;

const originalConsole = { ...console };

async function load() {
  vi.resetModules();

  ({ register } = await import("./register"));

  ({ captureError } = await import("./capture"));

  ({ interfereSpanProcessors } = await import("./span-processors"));
}

beforeAll(async () => {
  collector = await receiver();
});

beforeEach(async () => {
  vi.clearAllMocks();

  registerProvider = vi.spyOn(trace, "setGlobalTracerProvider");

  registerLogger = vi.spyOn(logs, "setGlobalLoggerProvider");

  registerMeter = vi.spyOn(metrics, "setGlobalMeterProvider");

  registerInstrumentation = vi.spyOn(
    UndiciInstrumentation.prototype,
    "setTracerProvider",
  );

  warn = vi.spyOn(console, "warn");

  collector.reset();

  vi.stubEnv("INTERFERE_API_KEY", "key+value");

  vi.stubEnv("INTERFERE_API_URL", collector.url);

  vi.stubEnv("INTERFERE_SOURCE_ID", "a".repeat(40));

  vi.stubEnv("OTEL_BSP_SCHEDULE_DELAY", "20");

  await load();
});

afterEach(async () => {
  Object.assign(console, originalConsole);

  await Promise.all(
    registerProvider.mock.calls.map(async ([provider]) =>
      provider instanceof TracerProvider ? provider.shutdown() : undefined,
    ),
  );

  trace.disable();

  metrics.disable();

  logs.disable();

  context.disable();

  propagation.disable();

  Reflect.deleteProperty(
    globalThis,
    Symbol.for("@interfere/server-core/host-export"),
  );

  vi.unstubAllEnvs();
});

afterAll(async () => {
  await collector.close();

  vi.restoreAllMocks();
});

function hostOwnsOpenTelemetry(processors: SpanProcessor[] = []) {
  const exporter = new InMemorySpanExporter();

  const provider = new TracerProvider({
    spanProcessors: [...processors, new SimpleSpanProcessor({ exporter })],
  });

  expect(trace.setGlobalTracerProvider(provider)).toBe(true);

  registerProvider.mockClear();

  context.setGlobalContextManager(
    new AsyncLocalStorageContextManager().enable(),
  );

  propagation.setGlobalPropagator(new W3CTraceContextPropagator());

  return { exporter, provider, fields: propagation.fields() };
}

function expectNoGlobalWrites() {
  expect(registerProvider).not.toHaveBeenCalled();
  expect(registerLogger).not.toHaveBeenCalled();
  expect(registerMeter).not.toHaveBeenCalled();
  expect(registerInstrumentation).not.toHaveBeenCalled();
}

test("a host provider without interfereSpanProcessors() is adopted with one message and captured errors reach Interfere through an isolated provider", async () => {
  const host = hostOwnsOpenTelemetry();
  const loggerBefore = logs.getLoggerProvider();

  await register({ consoleBridge: false });

  await register({ consoleBridge: false });

  expectNoGlobalWrites();

  expect(propagation.fields()).toStrictEqual(host.fields);
  expect(logs.getLoggerProvider()).toBe(loggerBefore);

  expect(warn.mock.calls).toStrictEqual([
    [expect.stringContaining("add ...interfereSpanProcessors()")],
  ]);

  const { runtime } = await import("./runtime");

  expect(runtime.ownsTracing).toBe(false);

  const hostContext = host.provider
    .getTracer("host")
    .startActiveSpan("host-request", (span) => {
      captureError(new Error("boom-in-host"));

      span.end();

      return span.spanContext();
    });

  captureError(new Error("boom-outside"));

  expect(
    host.exporter
      .getFinishedSpans()
      .find((span) => span.name === "host-request")
      ?.events.map((event) => event.attributes?.["exception.message"]),
  ).toStrictEqual(["boom-in-host"]);

  await expect
    .poll(() => exceptions(collector.requests, "boom-outside"), {
      timeout: 5000,
    })
    .toHaveLength(1);

  const [outside] = exceptions(collector.requests, "boom-outside");

  expect(outside?.parentSpanId).toBeUndefined();
  expect(outside?.traceId).not.toBe(hostContext.traceId);

  await expect
    .poll(() => exceptions(collector.requests, "boom-in-host"), {
      timeout: 5000,
    })
    .toHaveLength(1);

  const [inside] = exceptions(collector.requests, "boom-in-host");

  expect(inside?.traceId).not.toBe(hostContext.traceId);

  expect(inside?.links).toMatchObject([
    { traceId: hostContext.traceId, spanId: hostContext.spanId },
  ]);

  expect(
    host.exporter.getFinishedSpans()[0]?.events[0]?.attributes,
  ).toHaveProperty(EXCEPTION_DELIVERY_ATTRIBUTE, "interfere");

  expect(
    exportedSpans(collector.requests).map((span) => span.name),
  ).not.toContain("host-request");
});

test("a host provider fed by interfereSpanProcessors() carries every captured error on its own spans with Interfere's release", async () => {
  expect.hasAssertions();

  const host = hostOwnsOpenTelemetry(interfereSpanProcessors());

  await register({ consoleBridge: false });

  expectNoGlobalWrites();

  expect(warn).not.toHaveBeenCalled();

  host.provider.getTracer("host").startActiveSpan("host-request", (span) => {
    captureError(new Error("host-only"));

    span.end();
  });

  captureError(new Error("outside-host"));

  const hostSpans = host.exporter.getFinishedSpans();

  const event = hostSpans.find((span) => span.name === "host-request")
    ?.events[0];

  expect(event?.attributes).toHaveProperty("exception.message", "host-only");
  expect(event?.attributes).not.toHaveProperty(EXCEPTION_DELIVERY_ATTRIBUTE);

  expect(
    hostSpans.flatMap((span) =>
      span.events.map((item) => item.attributes?.["exception.message"]),
    ),
  ).toContain("outside-host");

  expect(
    hostSpans.flatMap((span) => Object.keys(span.resource.attributes)),
  ).not.toContain("release.slug");

  await host.provider.forceFlush();

  await expect
    .poll(
      () =>
        ["host-only", "outside-host"].flatMap((message) =>
          exceptions(collector.requests, message).map((delivered) => ({
            links: delivered.links,
            release: String(
              attribute(delivered.resource, "release.slug"),
            ).startsWith("rel_"),
            sdk: attribute(delivered.resource, "interfere.sdk.name"),
          })),
        ),
      { timeout: 5000 },
    )
    .toStrictEqual(
      Array.from({ length: 2 }, () => ({
        links: [],
        release: true,
        sdk: "@interfere/vite",
      })),
    );
});

test.each([
  {
    consoleBridge: undefined,
    expected: ["debug", "log", "info", "warn", "error"],
  },
  { consoleBridge: true, expected: ["debug", "log", "info", "warn", "error"] },
  { consoleBridge: false, expected: [] },
  { consoleBridge: {}, expected: ["debug", "log", "info", "warn", "error"] },
  {
    consoleBridge: { level: "debug" },
    expected: ["debug", "log", "info", "warn", "error"],
  },
  {
    consoleBridge: { level: "info" },
    expected: ["log", "info", "warn", "error"],
  },
  { consoleBridge: { level: "warn" }, expected: ["warn", "error"] },
  { consoleBridge: { level: "error" }, expected: ["error"] },
] as const)(
  "bridges console into the host logger with $consoleBridge",
  async ({ consoleBridge, expected }) => {
    expect.assertions(8);

    const records = new InMemoryLogRecordExporter();

    const hostLogger = new LoggerProvider({
      processors: [new SimpleLogRecordProcessor({ exporter: records })],
    });

    logs.setGlobalLoggerProvider(hostLogger);

    trace.setGlobalTracerProvider(new TracerProvider());

    registerLogger.mockClear();

    try {
      const methods = ["debug", "log", "info", "warn", "error"] as const;
      const originals = { ...console };

      await register(omitUndefined({ consoleBridge }));

      for (const method of methods) {
        expect(console[method] !== originals[method]).toBe(
          expected.some((bridged) => bridged === method),
        );

        console[method](`threshold-${method}`);
      }

      await setImmediate();

      expect(registerLogger).not.toHaveBeenCalled();
      expect(logs.getLoggerProvider()).toBe(hostLogger);

      expect(
        records.getFinishedLogRecords().map((record) => record.body),
      ).toStrictEqual(expected.map((method) => `threshold-${method}`));
    } finally {
      await hostLogger.shutdown();
    }
  },
);

test("a foreign propagator leaves Interfere owning the tracer provider with instrumentation off and one warning", async () => {
  propagation.setGlobalPropagator(new W3CTraceContextPropagator());

  await register({ consoleBridge: false });

  expect(registerProvider).toHaveBeenCalledTimes(1);
  expect(registerMeter).toHaveBeenCalledTimes(1);
  expect(registerInstrumentation).not.toHaveBeenCalled();
  expect(propagation.fields()).toStrictEqual(["traceparent", "tracestate"]);

  expect(warn.mock.calls).toStrictEqual([
    [expect.stringContaining("propagator already owns trace headers")],
  ]);
});
