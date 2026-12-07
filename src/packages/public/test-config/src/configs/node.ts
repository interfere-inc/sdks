import { fileURLToPath } from "node:url";
import { configDefaults, defineProject, mergeConfig } from "vitest/config";
import type { ViteUserConfig } from "vitest/config";

import { base } from "./base.ts";

export const node = (overrides: ViteUserConfig = {}) =>
  mergeConfig(
    mergeConfig(
      base,
      defineProject({
        test: {
          env: {
            WRANGLER_BUILD_CONDITIONS: "workerd,worker,browser",
            CLOUDFLARE_CF_FETCH_ENABLED: "false",
          },
          fsModuleCache: true,
          exclude: [
            ...configDefaults.exclude,
            "**/*.browser.test.{ts,tsx}",
            "**/*.worker.test.ts",
            "**/*.contract.test.ts",
          ],
          include: ["**/*.test.{ts,tsx}"],
          setupFiles: [
            fileURLToPath(
              new URL("../network/node-network-guard.ts", import.meta.url),
            ),
          ],
        },
      }),
    ),
    overrides,
  );
