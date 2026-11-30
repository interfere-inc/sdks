import { context, trace } from "@opentelemetry/api";
import type {
  Context,
  Span,
  SpanContext,
  SpanOptions,
  Tracer,
  TracerProvider,
} from "@opentelemetry/api";

const INTERACTION_VALIDATION_MS = 100;

const INTERACTION_END_DELAY_MS = 100;

const INTERACTION_MAX_DURATION_MS = 10_000;

interface InteractionWindow {
  readonly cap: ReturnType<typeof setTimeout>;
  idle: ReturnType<typeof setTimeout> | undefined;
  pending: number;
  readonly requests: SpanContext[];
}

/** The latest admitted user action's activity window: it records the requests that start in it, and an exception captured while it is open joins the one request it started. */
export class InteractionWindows {
  private current: InteractionWindow | null = null;

  /** Opens the window for an admitted user action, ending the open one. */
  open() {
    this.close();

    const opened: InteractionWindow = {
      cap: setTimeout(() => {
        this.end(opened);
      }, INTERACTION_MAX_DURATION_MS),
      idle: undefined,
      pending: 0,
      requests: [],
    };

    opened.idle = setTimeout(() => {
      this.end(opened);
    }, INTERACTION_VALIDATION_MS);

    this.current = opened;
  }

  /** The parent for an exception captured now: `ctx` itself when it holds a span, otherwise the only request the open window started. */
  parent(ctx: Context) {
    const requests = this.current?.requests ?? [];
    const [request] = requests;

    return requests.length !== 1 ||
      request === undefined ||
      trace.getSpanContext(ctx)
      ? ctx
      : trace.setSpanContext(ctx, request);
  }

  /** Starts a request span; the open window records it and stays open until it ends. */
  startRequest(ctx: Context, start: (parent: Context) => Span) {
    const { current } = this;
    const span = start(ctx);

    if (current && this.current === current && !trace.getSpanContext(ctx)) {
      this.hold(current, span);
    }

    return span;
  }

  close() {
    if (this.current) {
      this.end(this.current);
    }
  }

  private hold(held: InteractionWindow, span: Span) {
    held.requests.push(span.spanContext());

    held.pending += 1;

    clearTimeout(held.idle);

    held.idle = undefined;

    const end = span.end.bind(span);
    let released = false;

    span.end = (endTime) => {
      end(endTime);

      if (released) {
        return;
      }

      released = true;

      held.pending -= 1;

      if (held.pending === 0 && this.current === held) {
        held.idle = setTimeout(() => {
          this.end(held);
        }, INTERACTION_END_DELAY_MS);
      }
    };
  }

  private end(ended: InteractionWindow) {
    if (this.current !== ended) {
      return;
    }

    this.current = null;

    clearTimeout(ended.idle);

    clearTimeout(ended.cap);
  }
}

/** Wraps a provider so the interaction windows record each request span its tracers start. */
export function interactionTracerProvider(
  provider: TracerProvider,
  windows: InteractionWindows,
) {
  return {
    getTracer: (...args: Parameters<TracerProvider["getTracer"]>) => {
      const tracer = provider.getTracer(...args);

      return {
        startSpan: (name: string, options?: SpanOptions, ctx?: Context) =>
          windows.startRequest(ctx ?? context.active(), (parent) =>
            tracer.startSpan(name, options, parent),
          ),
        startActiveSpan: tracer.startActiveSpan.bind(tracer),
      } satisfies Tracer;
    },
  } satisfies TracerProvider;
}
