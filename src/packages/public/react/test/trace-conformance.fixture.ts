import { SpanKind, context, propagation } from "@opentelemetry/api";
import type { TextMapPropagator } from "@opentelemetry/api";
import {
  W3CBaggagePropagator,
  W3CTraceContextPropagator,
} from "@opentelemetry/core";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
  StackContextManager,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import { registerBundledInstrumentations } from "../src/internal/otel/instrumentations/instrumentations.js";
import type { BundledInstrumentations } from "../src/internal/otel/instrumentations/instrumentations.js";
import { createTraceHeaderWriter } from "../src/internal/otel/trace-headers.js";

let handle: BundledInstrumentations | undefined;
let provider: TracerProvider | undefined;
let exporter = new InMemorySpanExporter();

const w3cBaggage = new W3CBaggagePropagator();

const sessionBaggage: TextMapPropagator = {
  fields: () => w3cBaggage.fields(),
  extract: (ctx) => ctx,
  inject: (ctx, carrier, setter) => {
    w3cBaggage.inject(
      propagation.setBaggage(
        ctx,
        propagation.createBaggage({
          "interfere.session.id": { value: "conformance-session" },
        }),
      ),
      carrier,
      setter,
    );
  },
};

const fixture = {
  async install(propagateTo: string[]) {
    handle?.dispose();

    await provider?.shutdown();

    exporter = new InMemorySpanExporter();

    context.disable();

    propagation.disable();

    context.setGlobalContextManager(new StackContextManager().enable());

    provider = new TracerProvider({
      spanProcessors: [new SimpleSpanProcessor({ exporter })],
    });

    handle = registerBundledInstrumentations({
      propagateTo,
      ignoreUrls: [],
      traceHeaders: createTraceHeaderWriter({
        baggage: sessionBaggage,
        traceContext: new W3CTraceContextPropagator(),
      }),
      tracerProvider: provider,
    });
  },
  async fetch(url: string) {
    const response = await fetch(url, {
      credentials: "include",
      headers: { authorization: "Bearer conformance" },
    });

    await response.text();

    return response.status;
  },
  async xhr(url: string) {
    return new Promise<number>((resolve) => {
      const xhr = new XMLHttpRequest();

      xhr.onloadend = () => resolve(xhr.status);

      xhr.open("GET", url);

      xhr.withCredentials = true;

      xhr.setRequestHeader("authorization", "Bearer conformance");

      xhr.send();
    });
  },
  clientSpans() {
    handle?.endOpenRequests();

    return exporter
      .getFinishedSpans()
      .filter((span) => span.kind === SpanKind.CLIENT)
      .map((span) => ({
        traceId: span.spanContext().traceId,
        spanId: span.spanContext().spanId,
        parentSpanId: span.parentSpanContext?.spanId ?? null,
        url: String(span.attributes["url.full"]),
        requestTraceId: span.attributes["interfere.request.trace_id"] ?? null,
      }));
  },
};

declare global {
  var traceConformanceFixture: typeof fixture;
}

globalThis.traceConformanceFixture = fixture;
