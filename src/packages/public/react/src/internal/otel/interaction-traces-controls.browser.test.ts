/// <reference types="@vitest/browser-playwright" />

import { ROOT_CONTEXT, context, trace } from "@opentelemetry/api";
import { beforeEach, expect, onTestFinished, test, vi } from "vitest";
import { cdp, userEvent } from "vitest/browser";

import {
  OFFLINE_URL,
  SAVE_URL,
  parentOf,
  rejectUnhandled,
  saveThenRaise,
  setupInteractionTraces,
  spanIdOf,
  traceOf,
} from "./interaction-traces.test-utils.js";

let page: ReturnType<typeof setupInteractionTraces>;

beforeEach(() => {
  page = setupInteractionTraces();
});

test("an Error from a timer with no interaction open is a root (N2)", async () => {
  await new Promise<void>((resolve) => {
    setTimeout(() => {
      console.error(new Error("Background poll failed"));

      resolve();
    }, 0);
  });

  const [exception] = page.exceptionSpans();

  expect(exception).toBeDefined();
  expect(exception?.parentSpanContext).toBeUndefined();
});

test("an Error after the window closed, 100 ms past its request, is a root outside the request's trace (N3)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save then wait", () => {
    done = (async () => {
      await fetch(SAVE_URL, { body: "{}", method: "POST" });
    })();
  });

  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

  onTestFinished(() => {
    vi.useRealTimers();
  });

  const { x, y, width, height } = save.getBoundingClientRect();

  await cdp().send("Input.dispatchMouseEvent", {
    type: "mousePressed",
    button: "left",
    clickCount: 1,
    x: x + width / 2,
    y: y + height / 2,
  });

  await cdp().send("Input.dispatchMouseEvent", {
    type: "mouseReleased",
    button: "left",
    clickCount: 1,
    x: x + width / 2,
    y: y + height / 2,
  });

  await done;

  await vi.advanceTimersByTimeAsync(300);

  const request = await page.requestSpan(SAVE_URL);

  await vi.advanceTimersByTimeAsync(100);

  console.error(new Error("Later, unrelated failure"));

  const [exception] = page.exceptionSpans();

  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});

test("a host context holding a span keeps parenting the request and the exception inside an interaction (N5)", async () => {
  const host = page.harness.handle.tracerProvider
    .getTracer("host")
    .startSpan("host operation", {}, ROOT_CONTEXT);

  let pending: Promise<Response> | undefined;

  const save = page.button("Save in host", () => {
    context.with(trace.setSpan(ROOT_CONTEXT, host), () => {
      pending = fetch(SAVE_URL, { body: "{}", method: "POST" });

      console.error(new Error("Host operation failed"));
    });
  });

  await userEvent.click(save);

  await pending;

  host.end();

  const request = await page.requestSpan(SAVE_URL);

  const recorded = page.harness.exporter
    .getFinishedSpans()
    .find((span) => span.name === "host operation");

  expect(parentOf(request)).toBe(host.spanContext().spanId);
  expect(page.exceptionSpans()).toHaveLength(0);
  expect(recorded?.events.map((event) => event.name)).toContain("exception");
});

test("with interaction capture off a click opens no window and the request and Error stay roots (N6)", async () => {
  page.disableInteractions();

  let done: Promise<void> | undefined;

  const save = page.button("Save untracked", () => {
    done = saveThenRaise();
  });

  await userEvent.click(save);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  const [exception] = page.exceptionSpans();

  expect(request?.parentSpanContext).toBeUndefined();
  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});

test("a programmatic click opens no window (N7)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save programmatically", () => {
    done = saveThenRaise();
  });

  save.click();

  await done;

  const request = await page.requestSpan(SAVE_URL);

  const [exception] = page.exceptionSpans();

  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});

test("a rejected fetch's error still parents to its request span, which stays a root (N8)", async () => {
  let done: Promise<void> | undefined;

  const load = page.button("Load offline", () => {
    done = (async () => {
      try {
        await fetch(OFFLINE_URL);
      } catch (error) {
        if (error instanceof Error) {
          rejectUnhandled(error);
        }
      }
    })();
  });

  await userEvent.click(load);

  await done;

  const request = await page.requestSpan(OFFLINE_URL);

  const [exception] = page.exceptionSpans();

  expect(request?.parentSpanContext).toBeUndefined();
  expect(parentOf(exception)).toBe(spanIdOf(request));
});

test("an Error raised in a click before its request starts stays a root (N9)", async () => {
  let pending: Promise<Response> | undefined;

  const save = page.button("Validate then save", () => {
    console.error(new Error("Form is invalid"));

    pending = fetch(SAVE_URL, { body: "{}", method: "POST" });
  });

  await userEvent.click(save);

  await pending;

  const request = await page.requestSpan(SAVE_URL);

  const [exception] = page.exceptionSpans();

  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});

test("a navigation ends the window, so an Error after it stays out of the click's request (N10)", async () => {
  let done: Promise<void> | undefined;

  const go = page.button("Go", () => {
    done = (async () => {
      await fetch(SAVE_URL, { body: "{}", method: "POST" });

      globalThis.history.pushState(null, "", "/interaction-next");

      console.error(new Error("Next page failed"));
    })();
  });

  await userEvent.click(go);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  const [exception] = page.exceptionSpans();

  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});
