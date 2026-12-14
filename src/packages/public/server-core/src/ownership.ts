import { ProxyTracerProvider, logs, trace } from "@opentelemetry/api";
import type {
  Attributes,
  LoggerProvider,
  TracerProvider,
} from "@opentelemetry/api";

import { hostExportsToInterfere } from "./host-export.js";

/** Logged once when Interfere owns the tracer provider but another owner registered the propagator first. */
export const EXISTING_PROPAGATOR_WARNING =
  "[interfere] Another OpenTelemetry propagator already owns trace headers, so Interfere will not inject its own.";

// oxlint-disable-next-line typescript/no-deprecated -- OTel 1.x exposes the registered provider only through its proxy delegate; a fresh proxy yields the shared no-op delegate.
const UNREGISTERED_TRACER_PROVIDER = new ProxyTracerProvider().getDelegate();

/** The tracer provider another owner registered globally, or `null` while the API still serves its no-op delegate. */
export function registeredTracerProvider() {
  const provider = trace.getTracerProvider();

  const delegate =
    // oxlint-disable-next-line typescript/no-deprecated -- OTel 1.x exposes the registered provider only through its proxy delegate.
    provider instanceof ProxyTracerProvider ? provider.getDelegate() : provider;

  return (
    delegate === UNREGISTERED_TRACER_PROVIDER ? null : delegate
  ) satisfies TracerProvider | null;
}

const ADOPTED_PROVIDER_WARNING =
  "[interfere] Found an OpenTelemetry tracer provider this application registered first (for example @vercel/otel, Sentry or dd-trace), so Interfere records on its spans and leaves its exporters alone. Server errors and request metrics still reach Interfere. To send its traces to Interfere too, add ...interfereSpanProcessors() to its span processors.";

const DATADOG_TRACER_WARNING =
  "[interfere] dd-trace is also tracing this process without its OpenTelemetry bridge, so Datadog and Interfere record separate traces and dd-trace owns outbound trace headers. Set DD_TRACE_OTEL_ENABLED=true and register dd-trace's TracerProvider before Interfere to keep one trace.";

/** Whether dd-trace instruments this process; without its OpenTelemetry bridge it writes outbound trace headers itself. */
export function datadogTracerActive() {
  return "_ddtrace" in globalThis;
}

let adoptionLogged = false;
let datadogLogged = false;

/**
 * Whether Interfere owns OpenTelemetry tracing for this process: true unless
 * another owner registered a tracer provider first. Logs once when it adopts
 * a provider that does not export to Interfere.
 */
export function interfereOwnsTracing() {
  const owns = registeredTracerProvider() === null;

  if (!owns && !adoptionLogged && !hostExportsToInterfere()) {
    adoptionLogged = true;

    console.warn(ADOPTED_PROVIDER_WARNING);
  }

  if (owns && datadogTracerActive() && !datadogLogged) {
    datadogLogged = true;

    console.warn(DATADOG_TRACER_WARNING);
  }

  return owns;
}

/**
 * The logger provider another owner registered globally, or `null` while the
 * logs API still serves its proxy. The API exposes no public query for this.
 *
 * WARNING: `_getDelegate` is the proxy's internal marker; a registered
 * provider is returned directly and has no such method. Re-check when
 * `@opentelemetry/api` changes its proxy shape.
 */
export function registeredLoggerProvider() {
  const provider = logs.getLoggerProvider();

  return (
    "_getDelegate" in provider ? null : provider
  ) satisfies LoggerProvider | null;
}

interface ProviderResource {
  readonly _resource?: { readonly attributes?: Attributes };
}

function exposesResource(
  provider: TracerProvider,
): provider is TracerProvider & ProviderResource {
  return "_resource" in provider;
}

/**
 * The `service.name` on a registered provider's resource, or `null` when it
 * cannot be read.
 *
 * WARNING: OpenTelemetry SDK 2.x and 3.x keep the resource in the private
 * `_resource` field and expose no public accessor. Re-check when the SDK
 * changes its provider shape.
 */
export function providerServiceName(provider: TracerProvider | null) {
  if (provider === null || !exposesResource(provider)) {
    return null;
  }

  // oxlint-disable-next-line eslint/no-underscore-dangle -- The SDK exposes the resource only through this private field.
  const name = provider._resource?.attributes?.["service.name"];

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- A private SDK field has no contract; only a string service name is usable.
  if (typeof name !== "string" || name.startsWith("unknown_service")) {
    return null;
  }

  return name;
}
