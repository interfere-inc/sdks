import { setInjectedConfiguration } from "@interfere/test-config/injected-configuration";
import { context, propagation, trace } from "@opentelemetry/api";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
} from "@opentelemetry/sdk-trace";
import { HttpResponse, http } from "msw";
import { afterEach, beforeEach, expect, test } from "vitest";

import { DISABLE_ALL_PLUGINS } from "../test/fixtures/disable-all-plugins.js";
import { worker } from "../test/msw.js";
import { capture, continueTrace, span } from "./api.js";
import { createKernel } from "./internal/kernel.js";
import type { Kernel } from "./internal/kernel.js";
import {
  registerKernel,
  unregisterKernel,
} from "./internal/kernel-registry.js";

const API = "https://continue-trace.invalid";

const TRACE_ID = "4bf92f3577b34da6a3ce929d0e0e4736";

const SPAN_ID = "00f067aa0ba902b7";

const TRACEPARENT = `00-${TRACE_ID}-${SPAN_ID}-01`;

let kernel: Kernel | undefined;

let spans: InMemorySpanExporter;

beforeEach(async () => {
  setInjectedConfiguration("__INTERFERE_PLUGINS__", undefined);

  setInjectedConfiguration("__INTERFERE_RELEASE_TOKEN__", "interfere_pk_test");

  trace.disable();

  context.disable();

  propagation.disable();

  worker.use(
    http.get(`${API}/v3/config`, () =>
      HttpResponse.json({ plugins: DISABLE_ALL_PLUGINS }),
    ),
    http.all(`${API}/*`, () => new HttpResponse(null, { status: 204 })),
  );

  spans = new InMemorySpanExporter();

  kernel = await createKernel({
    opts: {
      apiHost: API,
      _internalAdditionalSpanProcessors: [
        new SimpleSpanProcessor({ exporter: spans }),
      ],
    },
  });

  kernel.syncProviderConfig({});

  registerKernel(kernel);
});

afterEach(async () => {
  try {
    if (kernel) {
      unregisterKernel(kernel);

      await kernel.dispose();
    }
  } finally {
    kernel = undefined;

    trace.disable();

    context.disable();

    propagation.disable();
  }
});

function exceptionSpans() {
  return spans
    .getFinishedSpans()
    .filter(
      (finished) =>
        finished.attributes["interfere.capture.kind"] === "exception",
    );
}

test("an error captured inside continueTrace exports as a child of the traceparent's span with no context manager registered", () => {
  continueTrace(TRACEPARENT, () => {
    capture(new Error("Fetch from API server returned non-OK status 503"));
  });

  const [exported] = exceptionSpans();

  expect(exported?.spanContext().traceId).toBe(TRACE_ID);

  expect(exported?.parentSpanContext?.spanId).toBe(SPAN_ID);
});

test("continueTrace returns the function's result and a span started inside it joins the trace", () => {
  const result = continueTrace(TRACEPARENT, () => span("child", () => 7));

  expect(result).toBe(7);

  const child = spans
    .getFinishedSpans()
    .find((finished) => finished.name === "child");

  expect(child?.spanContext().traceId).toBe(TRACE_ID);

  expect(child?.parentSpanContext?.spanId).toBe(SPAN_ID);
});

test.each(["", "not-a-traceparent", `00-${"0".repeat(32)}-${SPAN_ID}-01`])(
  "an unusable traceparent %j runs the function outside any trace",
  (traceparent) => {
    const result = continueTrace(traceparent, () => {
      capture(new Error("no trace"));

      return "ran";
    });

    expect(result).toBe("ran");

    const [exported] = exceptionSpans();

    expect(exported?.spanContext().traceId).not.toBe(TRACE_ID);

    expect(exported?.parentSpanContext).toBeUndefined();
  },
);

test("the trace ends when continueTrace returns", () => {
  continueTrace(TRACEPARENT, () => undefined);

  capture(new Error("after"));

  const [exported] = exceptionSpans();

  expect(exported?.spanContext().traceId).not.toBe(TRACE_ID);

  expect(exported?.parentSpanContext).toBeUndefined();
});

test("an error captured inside span() with no context manager registered records on that span", () => {
  span("op", () => {
    capture(new Error("inside op"));
  });

  const op = spans
    .getFinishedSpans()
    .find((finished) => finished.name === "op");

  expect(op?.events.map((event) => event.name)).toContain("exception");

  expect(exceptionSpans()).toHaveLength(0);
});
