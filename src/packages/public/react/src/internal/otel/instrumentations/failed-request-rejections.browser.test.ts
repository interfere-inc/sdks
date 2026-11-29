import { HttpResponse, http } from "msw";
import { beforeEach, expect, onTestFinished, test } from "vitest";

import { setupErrorsPlugin } from "../../../../test/fixtures/errors.test-utils.js";
import { worker } from "../../../../test/msw.js";
import { registerBundledInstrumentations } from "./instrumentations.js";

const OFFLINE_URL = `${location.origin}/api/offline`;

let harness: ReturnType<typeof setupErrorsPlugin>;

beforeEach(() => {
  harness = setupErrorsPlugin();

  const { dispose } = registerBundledInstrumentations({
    ignoreUrls: [],
    tracerProvider: harness.handle.tracerProvider,
  });

  onTestFinished(dispose);

  worker.use(http.get(OFFLINE_URL, () => HttpResponse.error()));
});

async function failedFetch() {
  try {
    await fetch(OFFLINE_URL);
  } catch (error) {
    if (error instanceof Error) {
      return error;
    }
  }

  throw new Error("Expected the fetch to reject");
}

function rejectUnhandled(reason: Error) {
  const event = new PromiseRejectionEvent("unhandledrejection", {
    promise: Promise.resolve(),
    reason,
    cancelable: true,
  });

  event.preventDefault();

  globalThis.dispatchEvent(event);
}

function scoped(scope: string) {
  return harness.exporter
    .getFinishedSpans()
    .filter((span) => span.instrumentationScope.name === scope);
}

function exceptionSpans() {
  return scoped("@interfere/react/exception");
}

function offlineFetchSpans() {
  return scoped("@opentelemetry/browser-instrumentation/fetch").filter(
    (span) => span.attributes["url.full"] === OFFLINE_URL,
  );
}

async function fetchSpan() {
  await expect
    .poll(() => offlineFetchSpans().length, { timeout: 5000 })
    .toBe(1);

  return offlineFetchSpans()[0];
}

test("an unhandled rejection from a failed fetch is a child of that fetch's request span", async () => {
  const reason = await failedFetch();

  const request = await fetchSpan();

  rejectUnhandled(reason);

  const [exception] = exceptionSpans();

  expect(reason).toBeInstanceOf(TypeError);
  expect(exception?.spanContext().traceId).toBe(request?.spanContext().traceId);

  expect(exception?.parentSpanContext?.spanId).toBe(
    request?.spanContext().spanId,
  );
});

test("an error wrapping a failed fetch in its cause joins that fetch's trace", async () => {
  const cause = await failedFetch();

  const request = await fetchSpan();

  rejectUnhandled(new Error("Loading items failed", { cause }));

  const [exception] = exceptionSpans();

  expect(exception?.spanContext().traceId).toBe(request?.spanContext().traceId);
});

test("an unrelated rejection after a failed fetch stays out of that fetch's trace", async () => {
  await failedFetch();

  const request = await fetchSpan();

  rejectUnhandled(new TypeError("Failed to fetch"));

  const [exception] = exceptionSpans();

  expect(exception).toBeDefined();
  expect(exception?.parentSpanContext).toBeUndefined();

  expect(exception?.spanContext().traceId).not.toBe(
    request?.spanContext().traceId,
  );
});
