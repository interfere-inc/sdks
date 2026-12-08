import { defineConfig } from "vitest/config";
import { browser } from "@interfere/test-config/browser";
import { integration } from "@interfere/test-config/integration";
import { node } from "@interfere/test-config/node";

export default defineConfig({
  root: import.meta.dirname,
  test: {
    projects: [
      node({ test: { name: "node" } }),
      integration(
        {},
        { root: import.meta.dirname, test: { name: "integration" } },
      ),
      browser({ test: { name: "browser" } }),
    ],
  },
});
