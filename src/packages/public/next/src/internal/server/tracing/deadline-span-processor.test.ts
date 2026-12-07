import { SpanStatusCode, context, trace } from "@opentelemetry/api";
import { AsyncLocalStorageContextManager } from "@interfere/server-core/otel/context-async-hooks";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
} from "@interfere/server-core/otel/sdk/trace/processing";
import { TracerProvider } from "@interfere/server-core/otel/sdk/trace/provider";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { deadlineSpanProcessor } from "./deadline-span-processor.js";

const REQUEST_CONTEXT = Symbol.for("@vercel/request-context");

const MAX_DURATION_MS = 180_000;

let exporter: InMemorySpanExporter;

let provider: TracerProvider;

let flushes: number;

let currentDeadline: number | undefined;

function exportedNames() {
  return exporter.getFinishedSpans().map((span) => span.name);
}

function startNextSpan(name: string) {
  return trace.getTracer("next.js").startSpan(name);
}

describe("Vercel maxDuration deadline flush", () => {
  beforeEach(() => {
    vi.useFakeTimers();

    flushes = 0;

    currentDeadline = undefined;

    Reflect.set(globalThis, REQUEST_CONTEXT, {
      get: () =>
        currentDeadline === undefined ? {} : { deadline: currentDeadline },
    });

    exporter = new InMemorySpanExporter();

    provider = new TracerProvider({
      spanProcessors: [
        deadlineSpanProcessor(async () => {
          flushes += 1;

          await provider.forceFlush();
        }),
        new SimpleSpanProcessor({ exporter }),
      ],
    });

    trace.disable();

    context.disable();

    trace.setGlobalTracerProvider(provider);

    context.setGlobalContextManager(
      new AsyncLocalStorageContextManager().enable(),
    );
  });

  afterEach(async () => {
    context.disable();

    trace.disable();

    await provider.shutdown();

    Reflect.deleteProperty(globalThis, REQUEST_CONTEXT);

    vi.useRealTimers();
  });

  test("exports the spans still open before the invocation deadline, marked truncated", async () => {
    currentDeadline = Date.now() + MAX_DURATION_MS;

    startNextSpan("POST /merchant/billing");

    startNextSpan("fetch merchants-api");

    await vi.advanceTimersByTimeAsync(MAX_DURATION_MS - 10_000);

    expect(exportedNames()).toStrictEqual([]);

    await vi.advanceTimersByTimeAsync(10_000 - 1);

    const spans = exporter.getFinishedSpans();

    expect(spans.map((span) => span.name).toSorted()).toStrictEqual([
      "POST /merchant/billing",
      "fetch merchants-api",
    ]);

    expect(
      spans.map((span) => span.attributes["interfere.span.truncated"]),
    ).toStrictEqual([true, true]);

    expect(spans.map((span) => span.status.code)).toStrictEqual([
      SpanStatusCode.ERROR,
      SpanStatusCode.ERROR,
    ]);

    expect(flushes).toBe(1);
  });

  test("exports a span that ends before the deadline once, untouched, and never flushes at the deadline", async () => {
    currentDeadline = Date.now() + MAX_DURATION_MS;

    const span = startNextSpan("GET /fast");

    span.end();

    expect(exporter.getFinishedSpans()).toHaveLength(1);

    expect(
      exporter.getFinishedSpans()[0]?.attributes["interfere.span.truncated"],
    ).toBeUndefined();

    await vi.advanceTimersByTimeAsync(MAX_DURATION_MS);

    expect(exporter.getFinishedSpans()).toHaveLength(1);

    expect(flushes).toBe(0);
  });

  test("does not export a second copy when the framework ends the span after the truncation", async () => {
    currentDeadline = Date.now() + MAX_DURATION_MS;

    const span = startNextSpan("POST /merchant/billing");

    await vi.advanceTimersByTimeAsync(MAX_DURATION_MS - 1);

    expect(exportedNames()).toStrictEqual(["POST /merchant/billing"]);

    span.end();

    expect(exportedNames()).toStrictEqual(["POST /merchant/billing"]);
  });

  test("leaves spans alone when the runtime exposes no deadline", async () => {
    const span = startNextSpan("GET /local");

    expect(vi.getTimerCount()).toBe(0);

    await vi.advanceTimersByTimeAsync(MAX_DURATION_MS * 10);

    expect(exportedNames()).toStrictEqual([]);

    span.end();

    expect(exportedNames()).toStrictEqual(["GET /local"]);

    expect(flushes).toBe(0);
  });

  test("truncates only the invocation whose deadline passed when invocations share an instance", async () => {
    currentDeadline = Date.now() + 60_000;

    startNextSpan("short budget");

    currentDeadline = Date.now() + MAX_DURATION_MS;

    const long = startNextSpan("long budget");

    await vi.advanceTimersByTimeAsync(60_000 - 1);

    expect(exportedNames()).toStrictEqual(["short budget"]);

    long.end();

    expect(exportedNames()).toStrictEqual(["short budget", "long budget"]);

    expect(
      exporter.getFinishedSpans()[1]?.attributes["interfere.span.truncated"],
    ).toBeUndefined();
  });
});
