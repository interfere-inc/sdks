import type { ReadableSpan } from "@opentelemetry/sdk-trace";
import { HttpResponse, delay, http } from "msw";
import { expect, onTestFinished } from "vitest";

import { setupErrorsPlugin } from "../../../test/fixtures/errors.test-utils.js";
import { worker } from "../../../test/msw.js";
import { w3cTraceHeaders } from "../../../test/trace-headers.test-utils.js";
import { installViewCorrelation } from "./correlation.js";
import { registerBundledInstrumentations } from "./instrumentations/instrumentations.js";

export const SAVE_URL = `${location.origin}/api/contracts/42/performance-obligations`;

export const SLOW_URL = `${location.origin}/api/slow`;

export const OFFLINE_URL = `${location.origin}/api/offline`;

export const CURRENCIES_URL = `${location.origin}/api/merchants/42/currencies`;

const EXCEPTION_SCOPE = "@interfere/react/exception";

/** A kernel with the errors plugin, view correlation and request instrumentation wired to its interaction windows, as `wireOtel` wires them. */
export function setupInteractionTraces() {
  const harness = setupErrorsPlugin();
  const traceparents: (string | null)[] = [];
  const buttons: HTMLButtonElement[] = [];
  const originalUrl = globalThis.location.href;
  const originalState: unknown = globalThis.history.state;

  let enabled = true;

  const { kernel } = harness;

  const correlation = installViewCorrelation({
    documentContext: null,
    kernel: {
      interactions: kernel.interactions,
      isInteractionCaptureEnabled: () => enabled,
      isPageEventsCaptureEnabled: () => enabled,
      privacyPolicy: kernel.privacyPolicy,
      redactUrl: kernel.redactUrl,
      views: kernel.views,
    },
    loggerProvider: harness.handle.loggerProvider,
  });

  const requests = registerBundledInstrumentations({
    ignoreUrls: [],
    interactions: kernel.interactions,
    traceHeaders: w3cTraceHeaders(),
    tracerProvider: harness.handle.tracerProvider,
  });

  worker.use(
    http.post(SAVE_URL, ({ request }) => {
      traceparents.push(request.headers.get("traceparent"));

      return HttpResponse.json(
        { error: "Transaction price is locked" },
        { status: 400 },
      );
    }),
    http.get(SLOW_URL, async () => {
      await delay(400);

      return HttpResponse.json({ ok: true });
    }),
    http.get(OFFLINE_URL, () => HttpResponse.error()),
    http.get(CURRENCIES_URL, () =>
      HttpResponse.json({ error: "Forbidden" }, { status: 403 }),
    ),
  );

  onTestFinished(() => {
    requests.dispose();

    correlation.dispose();

    globalThis.history.replaceState(originalState, "", originalUrl);

    for (const element of buttons.splice(0)) {
      element.remove();
    }
  });

  const spans = (scope: string) =>
    harness.exporter
      .getFinishedSpans()
      .filter((span) => span.instrumentationScope.name === scope);

  return {
    harness,
    traceparents,
    disableInteractions: () => {
      enabled = false;
    },
    button: (label: string, onClick: () => void) => {
      const element = document.createElement("button");

      element.textContent = label;

      element.addEventListener("click", onClick);

      document.body.append(element);

      buttons.push(element);

      return element;
    },
    exceptionSpans: () => spans(EXCEPTION_SCOPE),
    interactionSpans: () =>
      harness.exporter
        .getFinishedSpans()
        .filter(
          (span) => span.attributes["interfere.capture.kind"] === "interaction",
        ),
    requestSpan: async (url: string) => {
      const matching = () =>
        harness.exporter
          .getFinishedSpans()
          .filter((span) => span.attributes["url.full"] === url);

      await expect
        .poll(() => matching().length, { timeout: 5000 })
        .toBeGreaterThan(0);

      return matching()[0];
    },
  };
}

export function parentOf(span: ReadableSpan | undefined) {
  return span?.parentSpanContext?.spanId;
}

export function spanIdOf(span: ReadableSpan | undefined) {
  return span?.spanContext().spanId;
}

export function traceOf(span: ReadableSpan | undefined) {
  return span?.spanContext().traceId;
}

export async function settle(ms: number) {
  await new Promise((resolve) => {
    setTimeout(resolve, ms);
  });
}

export function rejectUnhandled(reason: Error) {
  const event = new PromiseRejectionEvent("unhandledrejection", {
    promise: Promise.resolve(),
    reason,
    cancelable: true,
  });

  event.preventDefault();

  globalThis.dispatchEvent(event);
}

/** The production shape: an await, a POST answered 400, its body read, then an application Error reported through `console.error`. */
export async function saveThenRaise() {
  await Promise.resolve();

  const response = await fetch(SAVE_URL, { body: "{}", method: "POST" });

  const body: unknown = await response.json();

  console.error(
    new Error(
      `Could not preserve the transaction price: ${JSON.stringify(body)}`,
    ),
  );
}
