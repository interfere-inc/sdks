import { createServer } from "node:http";
import type { Server } from "node:http";
import { once } from "node:events";
import { context, trace } from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@opentelemetry/context-async-hooks";
import { W3CTraceContextPropagator } from "@opentelemetry/core";
import { TracerProvider } from "@opentelemetry/sdk-trace";
import { afterAll, afterEach, beforeAll, expect, test } from "vitest";

import { installOutboundPropagation } from "./outbound-propagation.js";

let server: Server;
let origin: string;
let other: Server;
let otherOrigin: string;
let stop: (() => void) | undefined;

const manager = new AsyncLocalStorageContextManager().enable();

const tracer = new TracerProvider().getTracer("outbound");

async function listen() {
  const listener = createServer((request, response) => {
    response.end(request.headers["traceparent"] ?? "");
  });

  listener.listen(0, "127.0.0.1");

  await once(listener, "listening");

  const address = listener.address();

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Node returns a string for Unix sockets; this test requires a TCP listener.
  if (address === null || typeof address === "string") {
    throw new Error("Expected a TCP address");
  }

  return { listener, url: `http://127.0.0.1:${address.port}` };
}

beforeAll(async () => {
  context.setGlobalContextManager(manager);

  ({ listener: server, url: origin } = await listen());

  ({ listener: other, url: otherOrigin } = await listen());
});

afterEach(() => {
  stop?.();

  stop = undefined;
});

afterAll(async () => {
  context.disable();

  server.close();

  other.close();

  await Promise.all([once(server, "close"), once(other, "close")]);
});

async function receivedHeaders(url: string, init?: RequestInit) {
  const span = tracer.startSpan("outbound");

  const response = await context.with(
    trace.setSpan(context.active(), span),
    async () => fetch(url, init),
  );

  span.end();

  const traceparent = await response.text();

  return { traceparent, traceId: span.spanContext().traceId };
}

test("adds trace headers to requests for a target origin", async () => {
  stop = installOutboundPropagation(new W3CTraceContextPropagator(), [
    new RegExp(`^${origin}(?:[/?#]|$)`, "u"),
  ]);

  const { traceparent, traceId } = await receivedHeaders(`${origin}/api`);

  expect(traceparent).toContain(traceId);
});

test("leaves requests to other origins alone", async () => {
  stop = installOutboundPropagation(new W3CTraceContextPropagator(), [
    new RegExp(`^${origin}(?:[/?#]|$)`, "u"),
  ]);

  const { traceparent } = await receivedHeaders(`${otherOrigin}/api`);

  expect(traceparent).toBe("");
});

test("never replaces a trace header the application set", async () => {
  stop = installOutboundPropagation(new W3CTraceContextPropagator(), [
    new RegExp(`^${origin}(?:[/?#]|$)`, "u"),
  ]);

  const own = "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01";

  const { traceparent } = await receivedHeaders(`${origin}/api`, {
    headers: { traceparent: own },
  });

  expect(traceparent).toBe(own);
});

test("stops adding headers once removed", async () => {
  installOutboundPropagation(new W3CTraceContextPropagator(), [
    new RegExp(`^${origin}(?:[/?#]|$)`, "u"),
  ])();

  const { traceparent } = await receivedHeaders(`${origin}/api`);

  expect(traceparent).toBe("");
});
