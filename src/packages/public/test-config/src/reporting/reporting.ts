import { relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

import type { BuiltinReporterOptions } from "vitest/node";

const repository = fileURLToPath(new URL("../../../../../..", import.meta.url));

export function githubReporters(runId: string | undefined) {
  if (!runId) {
    return [];
  }

  return [
    [
      "github-actions",
      {
        onWritePath: (path) => relative(repository, path).replaceAll("\\", "/"),
        displayAnnotations: false,
        jobSummary: { enabled: false },
      },
    ],
  ] satisfies ["github-actions", BuiltinReporterOptions["github-actions"]][];
}

export const reporting = defineConfig({
  test: {
    fsModuleCachePath: resolve("node_modules/.vitest-cache"),
    reporters: [
      "default",
      ...githubReporters(process.env["GITHUB_RUN_ID"]),
      [fileURLToPath(new URL("junit.ts", import.meta.url)), {}],
    ],
    outputFile: { junit: resolve("test-results/junit.xml") },
    coverage: {
      reportsDirectory: resolve("coverage"),
      exclude: [
        "**/dist/**",
        "**/*.d.{ts,mts,cts}",
        "**/*.test.{ts,tsx,mts,cts}",
        "**/test/**",
        "**/*.{fixture,mock}.{ts,tsx,mts,cts}",
        "**/{vitest,vite,tsdown}.config.{ts,mts,cts}",
        "**/*.gen.{ts,tsx,mts,cts}",
        "**/vitest-config/src/browser-{network,storage}.ts",
      ],
      include: ["src/**/*.{ts,tsx,mts,cts}"],
      provider: "istanbul",
      reportOnFailure: true,
      reporter: [
        "text-summary",
        [
          "lcov",
          {
            projectRoot: repository,
          },
        ],
      ],
    },
  },
});
