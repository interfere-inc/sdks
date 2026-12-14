import { trace } from "@opentelemetry/api";
import { TracerProvider } from "@opentelemetry/sdk-trace";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

await import("./ownership.js");

await import("./host-export.js");

beforeEach(() => {
  vi.resetModules();
});

afterEach(() => {
  trace.disable();

  Reflect.deleteProperty(
    globalThis,
    Symbol.for("@interfere/server-core/host-export"),
  );

  vi.unstubAllGlobals();

  vi.restoreAllMocks();
});

test("interfere owns tracing only when no provider is registered and warns once on adoption", async () => {
  const { interfereOwnsTracing } = await import("./ownership.js");

  const warn = vi.spyOn(console, "warn");

  expect(interfereOwnsTracing()).toBe(true);
  expect(warn).not.toHaveBeenCalled();

  const host = new TracerProvider();

  trace.setGlobalTracerProvider(host);

  expect(interfereOwnsTracing()).toBe(false);
  expect(interfereOwnsTracing()).toBe(false);

  expect(warn.mock.calls).toStrictEqual([
    [expect.stringContaining("add ...interfereSpanProcessors()")],
  ]);

  await host.shutdown();
});

test("a provider fed by interfereSpanProcessors() is adopted silently", async () => {
  const { interfereOwnsTracing } = await import("./ownership.js");

  const { markHostExport } = await import("./host-export.js");

  const warn = vi.spyOn(console, "warn");

  markHostExport();

  const host = new TracerProvider();

  trace.setGlobalTracerProvider(host);

  expect(interfereOwnsTracing()).toBe(false);
  expect(warn).not.toHaveBeenCalled();

  await host.shutdown();
});
