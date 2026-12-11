import { defineConfig, mergeConfig } from "vitest/config";
import type { ViteUserConfig } from "vitest/config";
import { chromium, integration } from "@interfere/test-config/integration";
import { node } from "@interfere/test-config/node";
import babel from "@rolldown/plugin-babel";
import react from "@vitejs/plugin-react";
import reactCompiler from "babel-plugin-react-compiler";

import { browser } from "@interfere/test-config/browser";

const browserProject = (name: string, overrides: ViteUserConfig = {}) =>
  browser(
    mergeConfig(
      {
        root: import.meta.dirname,
        publicDir: "test/public",
        optimizeDeps: {
          noDiscovery: true,
          exclude: ["fsevents", "@opentelemetry/otlp-transformer"],
          include: [
            "@opentelemetry/api",
            "@opentelemetry/sdk-trace > @opentelemetry/semantic-conventions",
            "workbox-background-sync/lib/QueueStore.js",
            "workbox-background-sync/lib/StorableRequest.js",
            "@interfere/types > @secretlint/core > @textlint/regexp-string-matcher",
            "@interfere/types > jose",
            "@interfere/types > validator/lib/isCreditCard.js",
            "@interfere/types > validator/lib/isEmail.js",
            "@interfere/types > validator/lib/isIBAN.js",
            "@interfere/types > validator/lib/isJWT.js",
            "@interfere/types > validator/lib/isMobilePhone.js",
          ],
        },
        plugins: [
          react(),
          babel({
            include: /\.tsx$/u,
            exclude: /\.test\.tsx$/u,
            plugins: [reactCompiler],
          }),
        ],
        test: {
          name,
          setupFiles: ["./test/setup.ts"],
        },
      },
      overrides,
    ),
    {},
    { network: false },
  );

const chromiumTests = "**/*.chromium.test.ts";

const nodeProject = node({ test: { name: "node", exclude: [chromiumTests] } });

const chromiumProject: ViteUserConfig = chromium(
  {},
  { test: { name: "chromium" } },
);

export default defineConfig({
  root: import.meta.dirname,
  test: {
    projects: [
      nodeProject,
      browserProject("browser", {
        optimizeDeps: { include: ["react-dom/client"] },
      }),
      browserProject("browser-react-18", {
        resolve: { alias: { react: "react-18", "react-dom": "react-dom-18" } },
        optimizeDeps: { include: ["react-dom-18/client"] },
        test: { provide: { testVariantOf: "browser (chromium)" } },
      }),
      {
        ...chromiumProject,
        test: { ...chromiumProject.test, include: [chromiumTests] },
      },
      integration(
        {},
        { root: import.meta.dirname, test: { name: "integration" } },
      ),
    ],
  },
});
