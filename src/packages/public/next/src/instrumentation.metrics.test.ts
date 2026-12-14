/* oxlint-disable typescript/no-deprecated */
import { setInjectedConfiguration } from "@interfere/test-config/injected-configuration";
import { mswServer } from "@interfere/test-config/msw-server";
import { SERVER_TRACING_GLOBAL } from "@interfere/types/sdk/server-tracing";
import type { TracerProvider } from "@interfere/server-core/otel/sdk/trace/provider";
import {
  SpanKind,
  context,
  logs,
  propagation,
  trace,
} from "@opentelemetry/api";
import type { ProxyTracerProvider } from "@opentelemetry/api";
import { once } from "node:events";
import { createServer } from "node:http";
import type { Server } from "node:http";
import { HttpResponse, http } from "msw";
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

const bodies: string[] = [];

const server = mswServer(
  http.post("*", async ({ request }) => {
    bodies.push(`${new URL(request.url).pathname} ${await request.text()}`);

    return HttpResponse.json({});
  }),
);

let collectorUrl: string;
let upstream: Server | undefined;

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

  bodies.length = 0;

  vi.stubEnv("INTERFERE_API_KEY", "interfere_pk_test");

  vi.stubEnv("INTERFERE_API_URL", collectorUrl);

  vi.stubEnv("INTERFERE_SOURCE_ID", "0123456789abcdef0123456789abcdef01234567");

  setInjectedConfiguration(SERVER_TRACING_GLOBAL, undefined);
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

  upstream?.closeAllConnections();

  upstream?.close();

  upstream = undefined;

  vi.unstubAllEnvs();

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

function metricsBody() {
  return bodies
    .filter((body) => body.startsWith("/drain/v1/metrics"))
    .join("\n");
}

test("a Next request span exports http.server.request.duration with its route", async () => {
  const { register, flush } = await import("./instrumentation.js");

  await register(options);

  const span = trace.getTracer("next.js").startSpan("GET /blog/[slug]", {
    kind: SpanKind.SERVER,
    attributes: {
      "http.method": "GET",
      "http.target": "/blog/secret-slug",
      "http.route": "/blog/[slug]",
      "http.status_code": 200,
    },
  });

  span.end();

  await flush();

  expect(metricsBody()).toContain("http.server.request.duration");
  expect(metricsBody()).toContain("/blog/[slug]");
  expect(metricsBody()).not.toContain("secret-slug");
});

test("outbound fetches export http.client.request.duration without adding headers", async () => {
  let seenHeaders: Record<string, string | string[] | undefined> = {};

  const created = createServer((request, response) => {
    seenHeaders = request.headers;

    response.end("ok");
  });

  upstream = created;

  await new Promise<void>((resolve) => {
    created.listen(0, "127.0.0.1", resolve);
  });

  const address = created.address();

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Node returns a string for Unix sockets; this test requires a TCP listener.
  if (address === null || typeof address === "string") {
    throw new Error("Expected a TCP address");
  }

  const { register, flush } = await import("./instrumentation.js");

  await register(options);

  await (await fetch(`http://127.0.0.1:${address.port}/users/42`)).text();

  await flush();

  expect(metricsBody()).toContain("http.client.request.duration");
  expect(metricsBody()).not.toContain("/users/42");
  expect(seenHeaders["baggage"]).toBeUndefined();
});

test("metrics: false exports no metrics", async () => {
  const { register, flush } = await import("./instrumentation.js");

  await register({ ...options, metrics: false });

  const span = trace.getTracer("next.js").startSpan("GET /x", {
    kind: SpanKind.SERVER,
    attributes: { "http.method": "GET", "http.status_code": 200 },
  });

  span.end();

  await flush();

  expect(metricsBody()).toBe("");
});
