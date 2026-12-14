import { setInjectedConfiguration } from "@interfere/test-config/injected-configuration";
/* oxlint-disable typescript/no-deprecated */
import { createServer } from "node:http";
import type { Server } from "node:http";
import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { once } from "node:events";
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

await import("./internal/server/runtime.js");

let server: Server;
let port: number;

const created: string[][] = [];

// oxlint-disable-next-line anti-slop/no-unknown-parameters -- diagnostics_channel publishes untyped messages; this is the boundary that narrows them.
function record(message: unknown) {
  if (
    message instanceof Object &&
    "request" in message &&
    message.request instanceof Object &&
    "headers" in message.request &&
    Array.isArray(message.request.headers)
  ) {
    created.push(message.request.headers.map(String));
  }
}

beforeAll(async () => {
  server = createServer((_request, response) => {
    response.end("{}");
  });

  server.listen(0, "127.0.0.1");

  await once(server, "listening");

  const address = server.address();

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Node returns a string for Unix sockets; this test requires a TCP listener.
  if (address === null || typeof address === "string") {
    throw new Error("Expected a TCP address");
  }

  ({ port } = address);
});

beforeEach(() => {
  vi.resetModules();

  created.length = 0;

  vi.stubEnv("VERCEL", undefined);

  vi.stubEnv("INTERFERE_API_KEY", "interfere_secret_us_propagation");

  vi.stubEnv("INTERFERE_API_URL", `http://127.0.0.1:${port}`);

  vi.stubEnv("INTERFERE_SOURCE_ID", "0123456789abcdef0123456789abcdef01234567");

  setInjectedConfiguration(SERVER_TRACING_GLOBAL, "full");
});

afterEach(async () => {
  unsubscribe("undici:request:create", record);

  const { runtime } = await import("./internal/server/runtime.js");

  await runtime.shutdown();

  const provider = (
    trace.getTracerProvider() as ProxyTracerProvider
  ).getDelegate() as Partial<TracerProvider>;

  await provider.shutdown?.();

  trace.disable();

  context.disable();

  propagation.disable();

  logs.disable();

  vi.unstubAllEnvs();
});

afterAll(async () => {
  server.close();

  await once(server, "close");
});

const options = {
  consoleBridge: false,
  captureUncaughtException: false,
  captureUnhandledRejection: false,
  metrics: false,
};

async function fetchInSpan(url: string) {
  subscribe("undici:request:create", record);

  const span = trace.getTracer("customer").startSpan("page");

  await context.with(trace.setSpan(context.active(), span), async () =>
    fetch(url).catch(() => undefined),
  );

  span.end();

  return span.spanContext().traceId;
}

test("off Vercel, propagateTo origins receive trace headers from server fetch", async () => {
  const { register } = await import("./instrumentation.js");

  await register({ ...options, propagateTo: [`https://127.0.0.1:${port}`] });

  const traceId = await fetchInSpan(`https://127.0.0.1:${port}/api`);

  const headers = created.find((entry) =>
    entry.some((value) => value.includes(traceId)),
  );

  expect(headers?.map((value) => value.toLowerCase())).toContain("traceparent");
});

test("off Vercel, other origins receive no trace headers", async () => {
  const { register } = await import("./instrumentation.js");

  await register({ ...options, propagateTo: ["https://api.example.com"] });

  const traceId = await fetchInSpan(`https://127.0.0.1:${port}/api`);

  expect(
    created.some((entry) => entry.some((value) => value.includes(traceId))),
  ).toBe(false);
});

test("leaves outbound trace headers to dd-trace when it traces the process", async () => {
  Object.assign(globalThis, { _ddtrace: {} });

  try {
    const { register } = await import("./instrumentation.js");

    await register({ ...options, propagateTo: [`https://127.0.0.1:${port}`] });

    const traceId = await fetchInSpan(`https://127.0.0.1:${port}/api`);

    expect(
      created.some((entry) => entry.some((value) => value.includes(traceId))),
    ).toBe(false);
  } finally {
    Reflect.deleteProperty(globalThis, "_ddtrace");
  }
});
