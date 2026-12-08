import { fileURLToPath } from "node:url";

import { playwright } from "@vitest/browser-playwright";
import { defineProject, mergeConfig } from "vitest/config";
import type { Plugin, ViteUserConfig } from "vitest/config";

import { base } from "./base.ts";
import { browserNetworkPlugin } from "../browser/browser-network-plugin.ts";
import { observePageEvents } from "../browser/browser-page-events.commands.ts";
import { collectGarbage } from "../browser/browser-gc.commands.ts";
import { parkPointer } from "../browser/browser-pointer.commands.ts";
import {
  printDocument,
  setColorScheme,
  setMediaType,
  setReducedMotion,
} from "../browser/browser-media.commands.ts";
import {
  closeBrowserPopups,
  setBrowserMetadata,
  setClipboardAccess,
  setVirtualAuthenticator,
} from "../browser/browser-platform.commands.ts";

const executablePath = process.env["CHROMIUM_EXECUTABLE_PATH"];

const packageDirectory = fileURLToPath(new URL("../../", import.meta.url));

// WARNING: Vite serves /@fs/ files only from the consumer's workspace root, so a project rooted outside this repository (test-config's own browser.chromium.test.ts) could not import the shared setup file below.
const serveSharedSetupFiles = {
  name: "interfere-vitest-config-setup-files",
  configResolved(config) {
    config.server.fs.allow.push(packageDirectory);
  },
} satisfies Plugin;

export const browser = (
  overrides: ViteUserConfig = {},
  launchOptions: NonNullable<
    Parameters<typeof playwright>[0]
  >["launchOptions"] = {},
  { network = true }: { network?: boolean } = {},
) => {
  const options: NonNullable<Parameters<typeof playwright>[0]> = {
    launchOptions,
    contextOptions: { permissions: ["clipboard-read", "clipboard-write"] },
  };

  if (executablePath) {
    options.launchOptions = { ...launchOptions, executablePath };
  }

  const provider = playwright(options);

  delete provider.prewarm;

  return mergeConfig(
    mergeConfig(
      base,
      defineProject({
        plugins: [browserNetworkPlugin, serveSharedSetupFiles],
        resolve: { conditions: ["browser"] },
        optimizeDeps: { include: ["msw > @mswjs/interceptors > debug"] },
        test: {
          browser: {
            commands: {
              closeBrowserPopups,
              collectGarbage,
              observePageEvents,
              parkPointer,
              printDocument,
              setBrowserMetadata,
              setClipboardAccess,
              setColorScheme,
              setMediaType,
              setReducedMotion,
              setVirtualAuthenticator,
            },
            enabled: true,
            headless: !process.env["UI"],
            instances: [{ browser: "chromium" }],
            locators: { exact: false },
            provider,
            screenshotFailures: false,
          },
          include: ["**/!(*.visual).browser.test.{ts,tsx}"],
          setupFiles: [
            ...(network
              ? [
                  fileURLToPath(
                    new URL("../browser/browser-network.ts", import.meta.url),
                  ),
                ]
              : []),
            fileURLToPath(
              new URL("../browser/browser-page-events.ts", import.meta.url),
            ),
            fileURLToPath(
              new URL("../browser/browser-pointer.ts", import.meta.url),
            ),
            fileURLToPath(
              new URL(
                "../browser/browser-storage-isolation.ts",
                import.meta.url,
              ),
            ),
          ],
        },
      }),
    ),
    overrides,
  );
};
