import { defineProject, mergeConfig } from "vitest/config";
import type { ViteUserConfig } from "vitest/config";

import { base } from "./base.ts";
import {
  networkGuard,
  nodeProcess,
  unitExclude,
  unitIsolation,
} from "./node-process.ts";
import type { ProjectClass } from "./test-class.ts";

export const node = (overrides: ViteUserConfig = {}) =>
  mergeConfig(
    mergeConfig(
      base,
      defineProject({
        test: {
          ...nodeProcess,
          exclude: unitExclude,
          include: ["**/*.test.{ts,tsx}"],
          setupFiles: [networkGuard, unitIsolation],
          provide: { testClass: "unit" satisfies ProjectClass },
        },
      }),
    ),
    overrides,
  );
