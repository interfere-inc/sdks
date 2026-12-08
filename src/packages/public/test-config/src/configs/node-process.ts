import { fileURLToPath } from "node:url";
import { configDefaults } from "vitest/config";

export const networkGuard = fileURLToPath(
  new URL("../network/node-network-guard.ts", import.meta.url),
);

export const unitIsolation = fileURLToPath(
  new URL("../isolation/unit-isolation.ts", import.meta.url),
);

export const nodeProcess = {
  env: {
    WRANGLER_BUILD_CONDITIONS: "workerd,worker,browser",
    CLOUDFLARE_CF_FETCH_ENABLED: "false",
  },
  fsModuleCache: true,
};

export const chromiumExclude = [
  ...configDefaults.exclude,
  "**/*.browser.test.{ts,tsx}",
  "**/*.worker.test.ts",
  "**/*.contract.test.ts",
];

export const integrationExclude = [
  ...chromiumExclude,
  "**/*.chromium.test.{ts,tsx}",
];

export const unitExclude = [
  ...integrationExclude,
  "**/*.integration.test.{ts,tsx}",
];
