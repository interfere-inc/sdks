import { setInjectedConfiguration } from "@interfere/test-config/injected-configuration";
/* oxlint-disable typescript/no-deprecated */
import { mswServer } from "@interfere/test-config/msw-server";
import { once } from "node:events";
import { HttpResponse, delay, http } from "msw";
import type { ProxyTracerProvider } from "@opentelemetry/api";
import { context, logs, propagation, trace } from "@opentelemetry/api";
import type { TracerProvider } from "@interfere/server-core/otel/sdk/trace/provider";
import { SERVER_TRACING_GLOBAL } from "@interfere/types/sdk/server-tracing";
import {
  afterAll,
  afterEach,
  beforeAll,
  beforeEach,
  expect,
  test,
  vi,
} from "vitest";

await import("./instrumentation.js");

await import("@vercel/otel");

const requests: string[] = [];

const paths: string[] = [];

const hold = { ms: 0 };

let delivered: PromiseWithResolvers<undefined>;

const collector = http.post("*", async ({ request }) => {
  const body = await request.text();

  await delay(hold.ms);

  requests.push(body);

  const { pathname } = new URL(request.url);

  paths.push(pathname);

  if (pathname.startsWith("/drain/")) {
    delivered.resolve(undefined);
  }

  return HttpResponse.json({});
});

const server = mswServer(collector);

let collectorUrl: string;

beforeAll(async () => {
  server.listen(0, "127.0.0.1");

  await once(server, "listening");

  const address = server.address();

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Node returns a string for Unix sockets; this test requires a TCP listener.
  if (address === null || typeof address === "string") {
    throw new Error("Expected a TCP address");
  }

  collectorUrl = `http://127.0.0.1:${address.port}`;
});

beforeEach(() => {
  vi.resetModules();

  requests.length = 0;

  paths.length = 0;

  delivered = Promise.withResolvers<undefined>();

  hold.ms = 0;

  vi.stubEnv("INTERFERE_API_KEY", "interfere_pk_test");

  vi.stubEnv("INTERFERE_API_URL", collectorUrl);

  vi.stubEnv("INTERFERE_SOURCE_ID", "0123456789abcdef0123456789abcdef01234567");

  vi.stubEnv("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT", `${collectorUrl}/v1/traces`);

  vi.stubEnv("OTEL_EXPORTER_OTLP_TRACES_PROTOCOL", "http/json");

  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "drain");
});

afterEach(async () => {
  const provider = (
    trace.getTracerProvider() as ProxyTracerProvider
  ).getDelegate() as Partial<TracerProvider>;

  await provider.shutdown?.();

  trace.disable();

  context.disable();

  propagation.disable();

  logs.disable();

  vi.unstubAllEnvs();

  vi.unstubAllGlobals();

  vi.restoreAllMocks();
});

afterAll(async () => {
  server.closeAllConnections();

  await server[Symbol.asyncDispose]();
});

const options = {
  consoleBridge: false,
  captureUncaughtException: false,
  captureUnhandledRejection: false,
};

async function exportSpan(name: string, flush: () => Promise<void>) {
  const span = trace.getTracer("customer").startSpan(name);

  expect(span.isRecording()).toBe(true);

  span.end();

  await flush();
}

test("full mode on Vercel exports each span to Interfere and to Vercel's own exporters", async () => {
  vi.stubEnv("VERCEL", "1");

  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "full");

  const { register, flush } = await import("./instrumentation.js");

  await register(options);

  await exportSpan("both-destinations", flush);

  expect(paths.toSorted()).toStrictEqual(["/drain/v1/traces", "/v1/traces"]);

  expect(requests.every((body) => body.includes("both-destinations"))).toBe(
    true,
  );
});

test("resource attributes from register() reach exported spans", async () => {
  vi.stubEnv("VERCEL", "1");

  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "full");

  const { register, flush } = await import("./instrumentation.js");

  await register({
    ...options,
    resourceAttributes: { "deployment.environment": "preview-x" },
  });

  await exportSpan("with-resource", flush);

  const interfere = requests[paths.indexOf("/drain/v1/traces")];

  expect(interfere).toContain("preview-x");
});

test("interfereSpanProcessors() exports an application-owned @vercel/otel provider's spans to Interfere", async () => {
  vi.stubEnv("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT", undefined);

  const { interfereSpanProcessors } = await import("./instrumentation.js");

  const { registerOTel } = await import("@vercel/otel");

  registerOTel({
    serviceName: "application-owned",
    spanProcessors: interfereSpanProcessors(),
  });

  const provider = (
    trace.getTracerProvider() as ProxyTracerProvider
  ).getDelegate() as Partial<TracerProvider>;

  await exportSpan("host-span", async () => {
    await provider.forceFlush?.();
  });

  expect(paths).toStrictEqual(["/drain/v1/traces"]);
  expect(requests[0]).toContain("host-span");
  expect(requests[0]).toContain("application-owned");
  expect(requests[0]).toContain("release.slug");
  expect(requests[0]).toContain("0123456");
  expect(requests[0]).toContain("@interfere/next");
});

test("interfereSpanProcessors() only correlates when no credential is configured", async () => {
  vi.stubEnv("INTERFERE_API_KEY", undefined);

  const { interfereSpanProcessors } = await import("./instrumentation.js");

  expect(interfereSpanProcessors()).toHaveLength(1);
});

test("register() captures the after() failures Next.js only logs", async () => {
  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "full");

  const { register, flush } = await import("./instrumentation.js");

  await register({ ...options, consoleBridge: { level: "error" } });

  console.error(
    "An error occurred in a function passed to `after()`:",
    new Error("after-task-failed"),
  );

  await flush();

  expect(JSON.stringify(requests)).toContain("after-task-failed");
  expect(JSON.stringify(requests)).toContain("auto.function.nextjs.after");
});

test("register() leaves other console errors to the console bridge", async () => {
  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "full");

  const { register, flush } = await import("./instrumentation.js");

  await register({ ...options, consoleBridge: { level: "error" } });

  console.error("Action error:", new Error("logged-not-thrown"));

  await flush();

  const traces = requests.filter(
    (_body, index) => paths[index] === "/drain/v1/traces",
  );

  expect(JSON.stringify(traces)).not.toContain("logged-not-thrown");
});
