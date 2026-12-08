import { fileURLToPath } from "node:url";
import { defineProject, mergeConfig } from "vitest/config";
import type { ViteUserConfig } from "vitest/config";

import { measuredTimeouts } from "../budgets/test-budgets.ts";
import { base } from "./base.ts";
import {
  chromiumExclude,
  integrationExclude,
  networkGuard,
  nodeProcess,
} from "./node-process.ts";
import type { ProjectClass } from "./test-class.ts";

export interface IntegrationOptions {
  resources?: readonly string[];
}

const browserClassGuard = fileURLToPath(
  new URL("../isolation/browser-class-guard.ts", import.meta.url),
);

interface Infrastructure {
  include: string[];
  exclude: string[];
  setupFiles: string[];
  resources: readonly string[];
  timeouts: ReturnType<typeof measuredTimeouts>;
}

const infrastructure = (
  { include, exclude, setupFiles, resources, timeouts }: Infrastructure,
  overrides: ViteUserConfig,
) =>
  mergeConfig(
    mergeConfig(
      base,
      defineProject({
        test: {
          ...nodeProcess,
          ...timeouts,
          include,
          exclude,
          setupFiles,
          provide: {
            testClass: "integration" satisfies ProjectClass,
            testResources: [...resources],
          },
        },
      }),
    ),
    overrides,
  );

/**
 * A project for `*.integration.test.{ts,tsx}` files: real processes, sockets
 * and containers are allowed (but not Chromium, which belongs in a
 * `chromium` project), outbound network stays denied, the resources it names
 * are started once by the test harness, and its timeouts come from the
 * package's measured `test-budgets.json`.
 */
export const integration = (
  options: IntegrationOptions = {},
  overrides: ViteUserConfig = {},
) => {
  if (overrides.root === undefined) {
    throw new Error(
      "integration() needs root: import.meta.dirname in its overrides, so the project reads its own package's test-budgets.json and not the working directory's",
    );
  }

  return infrastructure(
    {
      include: ["**/*.integration.test.{ts,tsx}"],
      exclude: integrationExclude,
      setupFiles: [networkGuard, browserClassGuard],
      resources: options.resources ?? [],
      timeouts: measuredTimeouts(overrides.root, "integration"),
    },
    overrides,
  );
};

/**
 * A project for `*.chromium.test.ts` files, which drive a real Chromium from
 * Node: an infrastructure project like `integration`, selecting only its own
 * class. Name it `chromium` so CI runs it in the isolated Chromium leg.
 */
export const chromium = (
  options: IntegrationOptions = {},
  overrides: ViteUserConfig = {},
) => {
  const project: ViteUserConfig = infrastructure(
    {
      include: [],
      exclude: chromiumExclude,
      setupFiles: [networkGuard],
      resources: options.resources ?? [],
      timeouts: {},
    },
    overrides,
  );

  const chromiumProject: ViteUserConfig = {
    ...project,
    test: { ...project.test, include: ["**/*.chromium.test.ts"] },
  };

  return chromiumProject;
};
