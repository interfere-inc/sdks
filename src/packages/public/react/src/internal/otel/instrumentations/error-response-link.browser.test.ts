import { HttpResponse, http } from "msw";
import { beforeEach, expect, onTestFinished, test } from "vitest";

import { linkErrorToResponse } from "../../../api.js";
import { setupErrorsPlugin } from "../../../../test/fixtures/errors.test-utils.js";
import { worker } from "../../../../test/msw.js";
import { registerBundledInstrumentations } from "./instrumentations.js";

const UNAVAILABLE_URL = `${location.origin}/api/unavailable`;

let harness: ReturnType<typeof setupErrorsPlugin>;

beforeEach(() => {
  harness = setupErrorsPlugin();

  const { dispose } = registerBundledInstrumentations({
    ignoreUrls: [],
    tracerProvider: harness.handle.tracerProvider,
  });

  onTestFinished(dispose);

  worker.use(
    http.get(UNAVAILABLE_URL, () =>
      HttpResponse.json(
        { code: "OPERATION_UNAVAILABLE", message: "Try again later" },
        { status: 503 },
      ),
    ),
  );
});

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

function unavailableFetchSpans() {
  return scoped("@opentelemetry/browser-instrumentation/fetch").filter(
    (span) => span.attributes["url.full"] === UNAVAILABLE_URL,
  );
}

async function fetchSpan() {
  await expect
    .poll(() => unavailableFetchSpans().length, { timeout: 5000 })
    .toBe(1);

  return unavailableFetchSpans()[0];
}

async function decodedFailure(response: Response) {
  const body: unknown = await response.json();

  return new Error(JSON.stringify(body));
}

test("an error decoded from a failed response and linked to it is a child of that response's request span", async () => {
  const response = await fetch(UNAVAILABLE_URL);

  const error = await decodedFailure(response);

  linkErrorToResponse(error, response);

  const request = await fetchSpan();

  rejectUnhandled(error);

  const [exception] = exceptionSpans();

  expect(response.status).toBe(503);
  expect(exception?.spanContext().traceId).toBe(request?.spanContext().traceId);

  expect(exception?.parentSpanContext?.spanId).toBe(
    request?.spanContext().spanId,
  );
});

test("an error wrapping a linked error in its cause joins the failed response's trace", async () => {
  const response = await fetch(UNAVAILABLE_URL);

  const cause = await decodedFailure(response);

  linkErrorToResponse(cause, response);

  const request = await fetchSpan();

  rejectUnhandled(new Error("Checkout failed", { cause }));

  const [exception] = exceptionSpans();

  expect(exception?.spanContext().traceId).toBe(request?.spanContext().traceId);
});

test("an unlinked error after a failed response stays out of that response's trace", async () => {
  const response = await fetch(UNAVAILABLE_URL);

  await decodedFailure(response);

  const request = await fetchSpan();

  rejectUnhandled(new Error("Unrelated failure"));

  const [exception] = exceptionSpans();

  expect(exception).toBeDefined();
  expect(exception?.parentSpanContext).toBeUndefined();

  expect(exception?.spanContext().traceId).not.toBe(
    request?.spanContext().traceId,
  );
});

test("an error linked to a response no instrumented request returned stays a root", () => {
  const error = new Error("Synthetic failure");

  linkErrorToResponse(error, new Response(null, { status: 503 }));

  rejectUnhandled(error);

  const [exception] = exceptionSpans();

  expect(exception).toBeDefined();
  expect(exception?.parentSpanContext).toBeUndefined();
});
