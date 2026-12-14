import {
  ProxyTracerProvider,
  context,
  logs,
  propagation,
  trace,
} from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@interfere/server-core/otel/context-async-hooks";
import { W3CTraceContextPropagator } from "@interfere/server-core/otel/core/propagation";
import { TracerProvider } from "@interfere/server-core/otel/sdk/trace/provider";
import { HttpResponse, http, passthrough } from "msw";
import { once } from "node:events";
import { createServer } from "node:http";
import { setupServer } from "msw/node";
import {
  afterAll,
  afterEach,
  assert,
  beforeAll,
  beforeEach,
  expect,
  onTestFinished,
  test,
  vi,
} from "vitest";
import type { MockInstance } from "vitest";

await import("./instrumentation.js");

const server = setupServer(
  http.post("https://collector.test/*", () => HttpResponse.json({})),
);

const foreignProviders: TracerProvider[] = [];

const originalConsole = { ...console };

let warn: MockInstance<Console["warn"]>;

function registerForeignProvider() {
  const provider = new TracerProvider();

  foreignProviders.push(provider);

  context.setGlobalContextManager(
    new AsyncLocalStorageContextManager().enable(),
  );

  if (!trace.setGlobalTracerProvider(provider)) {
    const proxy = trace.getTracerProvider();

    // oxlint-disable-next-line typescript/no-deprecated -- The API exposes the registered provider only through its proxy delegate.
    if (proxy instanceof ProxyTracerProvider) {
      proxy.setDelegate(provider);
    }
  }

  propagation.setGlobalPropagator(new W3CTraceContextPropagator());

  return provider;
}

function activeDelegate() {
  const provider = trace.getTracerProvider();

  // oxlint-disable-next-line typescript/no-deprecated -- The API exposes the registered provider only through its proxy delegate.
  return provider instanceof ProxyTracerProvider
    ? provider.getDelegate()
    : provider;
}

async function load() {
  vi.resetModules();

  return import("./instrumentation.js");
}

beforeAll(() => {
  server.listen({ onUnhandledFrame: "error" });
});

beforeEach(() => {
  vi.stubEnv("INTERFERE_API_KEY", "interfere_pk_test");

  vi.stubEnv("INTERFERE_API_URL", "https://collector.test");

  vi.stubEnv("INTERFERE_SOURCE_ID", "abc0123456789def0123456789abcdef01234567");

  vi.stubEnv("NODE_ENV", "test");

  warn = vi.spyOn(console, "warn");
});

afterEach(async () => {
  Object.assign(console, originalConsole);

  const { uninstallGlobalHandlers } =
    await import("./internal/server/capture/global-handlers.js");

  uninstallGlobalHandlers();

  await Promise.all(
    foreignProviders.splice(0).map(async (provider) => provider.shutdown()),
  );

  trace.disable();

  context.disable();

  propagation.disable();

  logs.disable();

  vi.unstubAllEnvs();

  vi.restoreAllMocks();
});

afterAll(() => {
  server.close();
});

test("register() after a foreign tracer provider leaves the provider, context manager and propagator untouched and still flushes", async () => {
  expect.hasAssertions();

  const foreign = registerForeignProvider();
  const contextManager = context.active();
  const fields = propagation.fields();

  const mod = await load();

  await mod.register();

  expect(activeDelegate()).toBe(foreign);

  expect(propagation.fields()).toStrictEqual(fields);

  expect(context.active()).toBe(contextManager);

  expect(warn).toHaveBeenCalledTimes(1);

  await expect(mod.flush()).resolves.toBeUndefined();
});

test("register() after a foreign tracer provider names interfereSpanProcessors() as the way to send its traces", async () => {
  expect.hasAssertions();

  registerForeignProvider();

  const mod = await load();

  await mod.register();

  expect(warn.mock.calls).toStrictEqual([
    [expect.stringContaining("add ...interfereSpanProcessors()")],
  ]);
});

test("a foreign provider that replaces the proxy delegate after register() does not break flush", async () => {
  expect.hasAssertions();

  const mod = await load();

  await mod.register();

  const interfereDelegate = activeDelegate();

  const foreign = registerForeignProvider();

  expect(activeDelegate()).toBe(foreign);

  expect(activeDelegate()).not.toBe(interfereDelegate);

  await expect(mod.flush()).resolves.toBeUndefined();
});

test("a foreign provider fed by interfereSpanProcessors() keeps every OpenTelemetry global and emits no warning", async () => {
  expect.hasAssertions();

  onTestFinished(() => {
    Reflect.deleteProperty(
      globalThis,
      Symbol.for("@interfere/server-core/host-export"),
    );
  });

  const foreign = registerForeignProvider();
  const loggerProvider = logs.getLoggerProvider();
  const fields = propagation.fields();

  const mod = await load();

  expect(mod.interfereSpanProcessors()).toHaveLength(3);

  await mod.register({ consoleBridge: true });

  expect(activeDelegate()).toBe(foreign);

  expect(propagation.fields()).toStrictEqual(fields);

  expect(logs.getLoggerProvider()).toBe(loggerProvider);

  expect(warn).not.toHaveBeenCalled();

  await expect(mod.flush()).resolves.toBeUndefined();
});

test("register(), capture and flush resolve beside a foreign provider whose tracer throws", async () => {
  expect.hasAssertions();

  trace.setGlobalTracerProvider({
    getTracer() {
      throw new Error("injected tracer failure");
    },
  });

  const collector = createServer((_, response) => {
    response.writeHead(204).end();
  }).listen(0, "127.0.0.1");

  onTestFinished(() => {
    collector.close();
  });

  await once(collector, "listening");

  const address = collector.address();

  assert(address instanceof Object);

  const url = `http://127.0.0.1:${address.port}`;

  server.use(http.all(`${url}/*`, () => passthrough()));

  vi.stubEnv("INTERFERE_API_URL", url);

  const mod = await load();

  await expect(
    mod.register({
      captureUncaughtException: false,
      captureUnhandledRejection: false,
      consoleBridge: false,
    }),
  ).resolves.toBeUndefined();

  await expect(
    mod.onRequestError(new Error("customer failure"), undefined, {
      routerKind: "App Router",
      routePath: "/broken",
      routeType: "route",
      renderSource: undefined,
      revalidateReason: undefined,
      renderType: undefined,
    }),
  ).resolves.toBeUndefined();

  await expect(mod.flush()).resolves.toBeUndefined();
});
