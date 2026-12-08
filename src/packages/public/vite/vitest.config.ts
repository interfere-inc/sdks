import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
import { browser } from "@interfere/test-config/browser";
import { chromium, integration } from "@interfere/test-config/integration";
import { node } from "@interfere/test-config/node";

const aliases = {
  "#request-flush": fileURLToPath(
    new URL("src/internal/server/request/flush.ts", import.meta.url),
  ),
  "#outbound-instrumentation": fileURLToPath(
    new URL("src/internal/server/outbound-instrumentation.ts", import.meta.url),
  ),
};

const sdkServer = {
  // WARNING: vi.resetModules() reloads inlined workspace code, so the OpenTelemetry SDK bundled into server-core must load natively to keep one class identity.
  deps: { external: [/\/server-core\/dist\/(?:otel|vendor)\//u] },
};

export default defineConfig({
  root: import.meta.dirname,
  test: {
    projects: [
      node({
        resolve: { alias: aliases },
        test: {
          name: "node",
          exclude: ["**/*.native.test.ts"],
          server: sdkServer,
        },
      }),
      integration(
        {},
        {
          root: import.meta.dirname,
          resolve: { alias: aliases },
          test: { name: "integration", server: sdkServer },
        },
      ),
      chromium(
        {},
        {
          resolve: { alias: aliases },
          test: { name: "chromium", server: sdkServer },
        },
      ),
      browser({
        optimizeDeps: {
          include: ["@opentelemetry/api"],
          exclude: ["fsevents", "@opentelemetry/otlp-transformer"],
        },
        test: { name: "browser" },
      }),
    ],
  },
});
