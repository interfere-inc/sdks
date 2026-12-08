import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
import { integration } from "@interfere/test-config/integration";
import { node } from "@interfere/test-config/node";

const otlpHttp = {
  alias: {
    "#otlp-http": fileURLToPath(new URL("src/otlp/node.ts", import.meta.url)),
  },
};

export default defineConfig({
  root: import.meta.dirname,
  test: {
    projects: [
      node({ resolve: otlpHttp, test: { name: "node" } }),
      integration(
        {},
        {
          root: import.meta.dirname,
          resolve: otlpHttp,
          test: { name: "integration" },
        },
      ),
    ],
  },
});
