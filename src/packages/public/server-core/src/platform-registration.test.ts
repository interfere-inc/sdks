import { exportedSpans } from "@interfere/test-utils/vitest/otlp";
import { receiver } from "@interfere/test-utils/vitest/telemetry-receiver";
import { context, logs, propagation, trace } from "@opentelemetry/api";
import type { AsyncLocalStorageContextManager } from "@opentelemetry/context-async-hooks";
import { resourceFromAttributes } from "@opentelemetry/resources";
import { W3CTraceContextPropagator } from "@opentelemetry/core";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import type { LoggerProvider } from "@opentelemetry/sdk-logs";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { startNodeRuntime } from "./node.js";
import type { NodeRuntimeInput } from "./node.js";
import { registeredTracerProvider } from "./ownership.js";
import { ServerRuntime } from "./runtime.js";

let collector: Awaited<ReturnType<typeof receiver>>;
let runtime: ServerRuntime;
let input: NodeRuntimeInput;
let host: TracerProvider | undefined;
let manager: AsyncLocalStorageContextManager | undefined;
let hostLogger: LoggerProvider | undefined;

beforeEach(async () => {
  collector = await receiver();

  runtime = new ServerRuntime("core-contract");

  input = {
    name: "core-contract",
    version: "1.0.0",
    apiUrl: collector.url,
    credential: { apiKey: "core-contract" },
    resourceAttributes: {},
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

  await hostLogger?.shutdown();

  hostLogger = undefined;

  host = undefined;

  manager?.disable();

  manager = undefined;

  trace.disable();

  context.disable();

  propagation.disable();

  logs.disable();

  await collector.close();

  vi.restoreAllMocks();

  vi.unstubAllEnvs();
});

test("a platform registration outside drain mode exports spans to Interfere and to the platform", async () => {
  const platform = new InMemorySpanExporter();

  await runtime.register(async () =>
    startNodeRuntime({
      ...input,
      vercel: true,
      registerPlatform: async ({ spanProcessors }) => {
        host = new TracerProvider({
          spanProcessors: [
            new SimpleSpanProcessor({ exporter: platform }),
            ...spanProcessors,
          ],
        });

        trace.setGlobalTracerProvider(host);

        await host.forceFlush();

        return host;
      },
    }),
  );

  expect(registeredTracerProvider()).toBe(host);

  trace.getTracer("app").startSpan("request").end();

  await runtime.flush();

  expect(platform.getFinishedSpans().map((span) => span.name)).toStrictEqual([
    "request",
  ]);

  expect(
    exportedSpans(collector.requests).map((span) => span.name),
  ).toStrictEqual(["request"]);
});

test.each([
  { host: "console", interfere: "console.example.com", warnings: 1 },
  { host: "console", interfere: "console", warnings: 0 },
])(
  "an adopted provider named $host with Interfere naming $interfere warns $warnings times",
  async ({ host: hostName, interfere, warnings }) => {
    host = new TracerProvider({
      resource: resourceFromAttributes({ "service.name": hostName }),
    });

    trace.setGlobalTracerProvider(host);

    const warn = vi.spyOn(console, "warn");

    await runtime.register(async () =>
      startNodeRuntime({
        ...input,
        resourceAttributes: { "service.name": interfere },
        options: { consoleBridge: false, tracing: "application" },
      }),
    );

    const named = warn.mock.calls.filter((call) =>
      String(call[0]).includes(`"${hostName}"`),
    );

    expect(named).toHaveLength(warnings);
  },
);
