import { ROOT_CONTEXT, TraceFlags, trace } from "@opentelemetry/api";
import type { SpanContext } from "@opentelemetry/api";
import { afterEach, expect, test } from "vitest";

import { InteractionWindows } from "./interactions.js";

const save: SpanContext = {
  spanId: "2".repeat(16),
  traceFlags: TraceFlags.SAMPLED,
  traceId: "1".repeat(32),
};

const currencies: SpanContext = {
  spanId: "4".repeat(16),
  traceFlags: TraceFlags.SAMPLED,
  traceId: "3".repeat(32),
};

const windows = new InteractionWindows();

afterEach(() => {
  windows.close();
});

test("an exception joins the only request its window started", () => {
  windows.open();

  windows.startRequest(ROOT_CONTEXT, () => trace.wrapSpanContext(save));

  expect(trace.getSpanContext(windows.parent(ROOT_CONTEXT))).toStrictEqual(
    save,
  );
});

test("an exception in a window that started two requests stays a root", () => {
  windows.open();

  windows.startRequest(ROOT_CONTEXT, () => trace.wrapSpanContext(save));

  windows.startRequest(ROOT_CONTEXT, () => trace.wrapSpanContext(currencies));

  expect(windows.parent(ROOT_CONTEXT)).toBe(ROOT_CONTEXT);
});

test("a context that already holds a span keeps it", () => {
  const host = trace.setSpanContext(ROOT_CONTEXT, currencies);

  windows.open();

  windows.startRequest(ROOT_CONTEXT, () => trace.wrapSpanContext(save));

  expect(windows.parent(host)).toBe(host);
});

test("a request started under a host span is not the window's request", () => {
  const host = trace.setSpanContext(ROOT_CONTEXT, currencies);

  windows.open();

  windows.startRequest(host, () => trace.wrapSpanContext(save));

  expect(windows.parent(ROOT_CONTEXT)).toBe(ROOT_CONTEXT);
});

test("a window that closes while its request starts, as a view reaching its age cap does, records nothing for the next window", () => {
  windows.open();

  windows.startRequest(ROOT_CONTEXT, () => {
    windows.close();

    return trace.wrapSpanContext(save);
  });

  windows.open();

  expect(windows.parent(ROOT_CONTEXT)).toBe(ROOT_CONTEXT);
});

test("no window open leaves the context unchanged", () => {
  expect(windows.parent(ROOT_CONTEXT)).toBe(ROOT_CONTEXT);
});
