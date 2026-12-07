import { SpanStatusCode } from "@opentelemetry/api";
import type { Context } from "@opentelemetry/api";
import type { SpanProcessor } from "@interfere/server-core/otel/sdk/trace/processing";
import type { Span } from "@interfere/server-core/otel/sdk/trace/provider";

import { contain } from "@interfere/server-core/contain";
import { settleFlush } from "@interfere/server-core/shutdown";

const REQUEST_CONTEXT = Symbol.for("@vercel/request-context");

const SITE = "Invocation deadline flush";

const MAX_MARGIN_MS = 3000;

const MARGIN_FRACTION = 0.2;

const TRUNCATED_ATTRIBUTE = "interfere.span.truncated";

interface VercelRequestContext {
  readonly get?: () =>
    | { readonly deadline?: number | string | Date }
    | undefined;
}

interface Invocation {
  readonly open: Map<string, Span>;
  readonly timer: ReturnType<typeof setTimeout>;
}

function invocationDeadline() {
  const host: typeof globalThis & {
    readonly [REQUEST_CONTEXT]?: VercelRequestContext;
  } = globalThis;

  const deadline = host[REQUEST_CONTEXT]?.get?.()?.deadline;

  const time =
    deadline === undefined ? Number.NaN : new Date(deadline).getTime();

  return Number.isNaN(time) ? undefined : time;
}

/** Ends and exports the spans an invocation still has open shortly before Vercel terminates it at its maxDuration. */
export function deadlineSpanProcessor(flush: () => Promise<void>) {
  const invocations = new Map<number, Invocation>();

  const deadlines = new WeakMap<object, number>();

  function truncate(deadline: number) {
    const invocation = invocations.get(deadline);

    invocations.delete(deadline);

    for (const span of invocation?.open.values() ?? []) {
      contain(SITE, () => {
        span.setAttribute(TRUNCATED_ATTRIBUTE, true);

        span.setStatus({
          code: SpanStatusCode.ERROR,
          message:
            "The function reached its maxDuration before this span ended",
        });

        span.end();
      });
    }

    void settleFlush(flush);
  }

  function arm(deadline: number) {
    const remaining = deadline - Date.now();

    const margin = Math.min(MAX_MARGIN_MS, remaining * MARGIN_FRACTION);

    const timer = setTimeout(
      () => {
        truncate(deadline);
      },
      Math.max(0, remaining - margin),
    );

    timer.unref();

    return timer;
  }

  return {
    async forceFlush() {
      await Promise.resolve();
    },
    onEnd(span) {
      contain(SITE, () => {
        const deadline = deadlines.get(span);

        const invocation =
          deadline === undefined ? undefined : invocations.get(deadline);

        if (deadline === undefined || !invocation) {
          return;
        }

        invocation.open.delete(span.spanContext().spanId);

        if (invocation.open.size === 0) {
          clearTimeout(invocation.timer);

          invocations.delete(deadline);
        }
      });
    },
    onStart(span: Span, _parentContext: Context) {
      contain(SITE, () => {
        const deadline = invocationDeadline();

        if (deadline === undefined) {
          return;
        }

        const invocation = invocations.get(deadline) ?? {
          open: new Map<string, Span>(),
          timer: arm(deadline),
        };

        invocation.open.set(span.spanContext().spanId, span);

        invocations.set(deadline, invocation);

        deadlines.set(span, deadline);
      });
    },
    async shutdown() {
      await Promise.resolve();
    },
  } satisfies SpanProcessor;
}
