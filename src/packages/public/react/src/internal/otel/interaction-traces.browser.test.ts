import { beforeEach, expect, test } from "vitest";
import { userEvent } from "vitest/browser";

import {
  CURRENCIES_URL,
  SAVE_URL,
  SLOW_URL,
  parentOf,
  saveThenRaise,
  setupInteractionTraces,
  spanIdOf,
  traceOf,
} from "./interaction-traces.test-utils.js";

let page: ReturnType<typeof setupInteractionTraces>;

beforeEach(() => {
  page = setupInteractionTraces();
});

test("an Error raised from a failed POST's response after an await is a child of that request, the only one its click started (P1)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save", () => {
    done = saveThenRaise();
  });

  await userEvent.click(save);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  const [exception] = page.exceptionSpans();

  expect(request?.parentSpanContext).toBeUndefined();
  expect(parentOf(exception)).toBe(spanIdOf(request));
  expect(traceOf(exception)).toBe(traceOf(request));
  expect(page.interactionSpans()).toHaveLength(0);
});

test("an immediate fetch and the Error raised from its response share the request's trace (P2)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save now", () => {
    const pending = fetch(SAVE_URL, { body: "{}", method: "POST" });

    done = (async () => {
      const response = await pending;

      console.error(new Error(`Save failed with ${response.status}`));
    })();
  });

  await userEvent.click(save);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  expect(parentOf(page.exceptionSpans()[0])).toBe(spanIdOf(request));
});

test("an XHR started after an await and the Error raised on its load share the request's trace (P3)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save with XHR", () => {
    done = (async () => {
      await Promise.resolve();

      await new Promise<void>((resolve) => {
        const xhr = new XMLHttpRequest();

        xhr.addEventListener("loadend", () => {
          console.error(new Error(`Save failed with ${xhr.status}`));

          resolve();
        });

        xhr.open("POST", SAVE_URL);

        xhr.send("{}");
      });
    })();
  });

  await userEvent.click(save);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  expect(request?.parentSpanContext).toBeUndefined();
  expect(parentOf(page.exceptionSpans()[0])).toBe(spanIdOf(request));
});

test("a request a click starts still sends its own trace in traceparent (P4)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save and propagate", () => {
    done = saveThenRaise();
  });

  await userEvent.click(save);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  expect(page.traceparents).toHaveLength(1);
  expect(page.traceparents[0]?.split("-")[1]).toBe(traceOf(request));
  expect(page.traceparents[0]?.split("-")[2]).toBe(spanIdOf(request));
});

test("two requests that fail in one click keep separate traces, and an Error after them stays a root (M1)", async () => {
  let done: Promise<void> | undefined;

  const refresh = page.button("Refresh", () => {
    done = (async () => {
      await Promise.all([
        fetch(SAVE_URL, { body: "{}", method: "POST" }),
        fetch(CURRENCIES_URL),
      ]);

      console.error(new Error("Refresh failed"));
    })();
  });

  await userEvent.click(refresh);

  await done;

  const save = await page.requestSpan(SAVE_URL);

  const currencies = await page.requestSpan(CURRENCIES_URL);

  const [exception] = page.exceptionSpans();

  expect(save?.parentSpanContext).toBeUndefined();
  expect(currencies?.parentSpanContext).toBeUndefined();
  expect(traceOf(save)).not.toBe(traceOf(currencies));
  expect(exception?.parentSpanContext).toBeUndefined();
});

test("an Error in a later interaction stays out of an earlier interaction's request trace (N1)", async () => {
  let done: Promise<void> | undefined;

  const save = page.button("Save first", () => {
    done = (async () => {
      await fetch(SAVE_URL, { body: "{}", method: "POST" });
    })();
  });

  const other = page.button("Open chart", () => {
    console.error(new Error("Chart series is undefined"));
  });

  await userEvent.click(save);

  await done;

  const request = await page.requestSpan(SAVE_URL);

  await userEvent.click(other);

  const [exception] = page.exceptionSpans();

  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});

test("a second click ends the first window, so an Error after it stays out of the first click's request (N4)", async () => {
  let slow: Promise<Response> | undefined;

  const load = page.button("Load", () => {
    slow = fetch(SLOW_URL);
  });

  const other = page.button("Other", () => {
    console.error(new Error("Second action failed"));
  });

  await userEvent.click(load);

  await userEvent.click(other);

  await slow;

  const request = await page.requestSpan(SLOW_URL);

  const [exception] = page.exceptionSpans();

  expect(request?.parentSpanContext).toBeUndefined();
  expect(exception?.parentSpanContext).toBeUndefined();
  expect(traceOf(exception)).not.toBe(traceOf(request));
});
