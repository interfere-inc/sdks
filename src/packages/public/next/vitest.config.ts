import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";
import type { ViteUserConfig } from "vitest/config";

import { browser } from "@interfere/test-config/browser";
import { chromium, integration } from "@interfere/test-config/integration";
import { node } from "@interfere/test-config/node";

const edgeTests = [
  "src/instrumentation.edge*.test.ts",
  "src/internal/server/exporters/edge-exporter.test.ts",
];

const edgeBundleTests = ["src/edge-bundle.qualification.ts"];

const chromiumTests = "**/*.chromium.test.ts";

const nodeServer = {
  // WARNING: vi.resetModules() reloads inlined workspace code, so the OpenTelemetry SDK bundled into server-core must load natively to keep one class identity.
  deps: { external: [/\/server-core\/dist\/(?:otel|vendor)\//u] },
};

const chromiumProject: ViteUserConfig = chromium(
  {},
  {
    test: {
      name: "chromium",
      server: nodeServer,
      globalSetup: ["./test/config-global-setup.ts"],
    },
  },
);

const edgeBundleProject: ViteUserConfig = integration(
  {},
  {
    root: import.meta.dirname,
    test: { name: "edge-bundle" },
  },
);

const edgeProject: ViteUserConfig = node({
  resolve: { conditions: ["edge-light"] },
  ssr: { resolve: { conditions: ["edge-light"] } },
  test: { name: "edge", environment: "edge-runtime" },
});

export default defineConfig({
  root: import.meta.dirname,
  test: {
    projects: [
      // WARNING: The edge group runs first because browser project transforms block Vite's main thread and stall cold edge module fetches for seconds on 4 vCPU runners.
      node({
        test: {
          name: "node",
          exclude: [...edgeTests, ...edgeBundleTests, chromiumTests],
          sequence: { groupOrder: 1 },
          server: nodeServer,
        },
      }),
      integration(
        {},
        {
          root: import.meta.dirname,
          test: {
            name: "integration",
            sequence: { groupOrder: 1 },
            server: nodeServer,
          },
        },
      ),
      {
        ...edgeProject,
        test: { ...edgeProject.test, include: edgeTests },
      },
      {
        ...edgeBundleProject,
        test: { ...edgeBundleProject.test, include: edgeBundleTests },
      },
      browser({
        optimizeDeps: {
          exclude: [
            "fsevents",
            "@opentelemetry/otlp-transformer",
            "@opentelemetry/sdk-trace",
            "@opentelemetry/context-async-hooks",
          ],
          include: ["@opentelemetry/api"],
        },
        plugins: [react()],
        test: {
          name: "browser",
          setupFiles: ["./test/setup-browser.ts"],
          sequence: { groupOrder: 1 },
        },
      }),
      {
        ...chromiumProject,
        test: { ...chromiumProject.test, include: [chromiumTests] },
      },
    ],
  },
});
