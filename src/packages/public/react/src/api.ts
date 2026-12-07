import {
  MECHANISM_TYPE,
  toError,
  toException,
} from "@interfere/types/sdk/errors";

import {
  SpanStatusCode,
  context,
  isSpanContextValid,
  trace,
} from "@opentelemetry/api";
import type { Span, SpanOptions } from "@opentelemetry/api";

import { apiScope, withApiScope } from "./internal/api-scope.js";
import { activeKernel } from "./internal/kernel-registry.js";
import { linkFailedResponse } from "./internal/otel/request-observer/failed-requests.js";
import { readTraceContext } from "./internal/otel/trace-headers.js";

const TRACER_NAME = "@interfere/react";

function tracer() {
  return activeKernel()?.getTracer(TRACER_NAME) ?? trace.getTracer(TRACER_NAME);
}

function isPromise<T>(value: unknown): value is Promise<T> {
  return (
    value !== null &&
    (typeof value === "object" || typeof value === "function") &&
    "then" in value &&
    typeof value.then === "function"
  );
}

/**
 * Runs `fn` inside a span that lasts until `fn` returns or, when it returns a
 * promise, until that promise settles. A throw or rejection is recorded on the
 * span and rethrown unchanged.
 *
 * The span is the active context only for the synchronous part of `fn`, up to
 * its first `await`. Code after an `await` runs under whatever context is
 * active at that moment, so spans it starts are not children of this span. To
 * parent them explicitly, use
 * `context.with(trace.setSpan(context.active(), span), () => ...)`; pass
 * `{ root: true }` to start a new trace.
 *
 * Before `init()`, `fn` still runs and its result is returned, but nothing is
 * recorded.
 */
export function span<T>(
  name: string,
  fn: (span: Span) => T,
  options?: SpanOptions,
): T;

export function span(
  name: string,
  // oxlint-disable-next-line anti-slop/no-unknown-returns -- The overload preserves the caller's result type while this implementation handles arbitrary synchronous and asynchronous results.
  fn: (span: Span) => unknown,
  options?: SpanOptions,
) {
  const parent = apiScope() ?? context.active();

  return tracer().startActiveSpan(name, options ?? {}, parent, (s) => {
    try {
      const result = withApiScope(trace.setSpan(parent, s), () => fn(s));

      if (isPromise(result)) {
        return result.then(
          (value) => {
            s.end();

            return value;
          },
          // oxlint-disable-next-line anti-slop/no-unknown-parameters -- Promise rejection reasons can be any JavaScript value and must be rethrown unchanged.
          (error: unknown) => {
            const e = toError(error);

            s.recordException(e);

            s.setStatus({ code: SpanStatusCode.ERROR, message: e.message });

            s.end();

            throw error;
          },
        );
      }

      s.end();

      return result;
    } catch (error) {
      const e = toError(error);

      s.recordException(e);

      s.setStatus({ code: SpanStatusCode.ERROR, message: e.message });

      s.end();

      throw error;
    }
  });
}

/**
 * Runs `fn` as part of the trace that a W3C `traceparent` names, so the spans
 * it starts and the errors captured while it runs are children of that span.
 * Use it when an error arrives later than the request it belongs to, for
 * example over a WebSocket, and the failure names the request's
 * `traceparent`. Like `span()`, the trace applies to the synchronous part of
 * `fn`. An empty or invalid `traceparent` runs `fn` unchanged.
 */
export function continueTrace<T>(traceparent: string, fn: () => T) {
  const remote = readTraceContext({
    get: (name) => (name === "traceparent" ? traceparent : null),
  });

  if (!remote || !isSpanContextValid(remote)) {
    return fn();
  }

  return withApiScope(
    trace.setSpanContext(apiScope() ?? context.active(), remote),
    fn,
  );
}

/** Captures any thrown value; calls before initialization are dropped. */
// oxlint-disable-next-line anti-slop/no-unknown-parameters -- The public capture API accepts arbitrary thrown values before normalizing them into exception telemetry.
export function capture(error: unknown) {
  activeKernel()?.recordException(toException(error), {
    mechanism: { handled: true, type: MECHANISM_TYPE.manual.capture },
  });
}

/**
 * Links an error decoded from a failed `fetch` response to the request that
 * returned it, so a later `capture(error)`, or an uncaught throw of it or of an
 * error whose `cause` chain holds it, is recorded as a child of that request's
 * span and joins the trace the request sent to the server. Call it where an HTTP
 * client turns the `Response` into an error. A response no instrumented
 * request returned links nothing.
 */
// oxlint-disable-next-line anti-slop/no-unknown-parameters -- HTTP clients throw arbitrary values decoded from a failed response.
export function linkErrorToResponse(error: unknown, response: Response) {
  linkFailedResponse(error, response);
}

export {
  requestCancellation,
  requestRecovered,
} from "./internal/otel/instrumentations/request/cancellation.js";
