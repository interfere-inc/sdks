import type { Meter } from "@opentelemetry/api";

const HOST_EXPORT = Symbol.for("@interfere/server-core/host-export");

interface HostExportState {
  attached: boolean;
  meter: Meter | null;
}

type HostExportStateHost = typeof globalThis & {
  [HOST_EXPORT]?: HostExportState;
};

function hostExportState() {
  const host: HostExportStateHost = globalThis;

  // WARNING: frameworks bundle server-core more than once; module-scoped state would not see interfereSpanProcessors() called from another copy.
  host[HOST_EXPORT] ??= { attached: false, meter: null };

  return host[HOST_EXPORT];
}

/** Records that an application-owned provider exports its spans to Interfere through `interfereSpanProcessors()`. */
export function markHostExport() {
  hostExportState().attached = true;
}

/** Whether an application-owned provider exports its spans to Interfere, so errors recorded on its spans need no second copy. */
export function hostExportsToInterfere() {
  return hostExportState().attached;
}

/** Binds Interfere's meter for HTTP server metrics recorded from an application-owned provider's spans and returns its unbind. */
export function bindHostMeter(meter: Meter) {
  const state = hostExportState();

  state.meter = meter;

  return () => {
    if (state.meter === meter) {
      state.meter = null;
    }
  };
}

/** Interfere's meter for an application-owned provider's spans, once `register()` binds it. */
export function hostMeter() {
  return hostExportState().meter;
}
