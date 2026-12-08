import { defineConfig } from "vitest/config";
import { chromium, integration } from "./src/configs/integration.ts";
import { node } from "./src/configs/node.ts";

export default defineConfig({
  root: import.meta.dirname,
  test: {
    projects: [
      node({ root: import.meta.dirname, test: { name: "node" } }),
      integration(
        {},
        { root: import.meta.dirname, test: { name: "integration" } },
      ),
      chromium({}, { root: import.meta.dirname, test: { name: "chromium" } }),
    ],
  },
});
