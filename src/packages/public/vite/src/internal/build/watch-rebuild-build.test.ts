import { readFileSync, readdirSync } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { build, createLogger } from "vite";
import type { Logger, Plugin } from "vite";
import {
  afterAll,
  afterEach,
  beforeAll,
  expect,
  onTestFinished,
  test,
  vi,
} from "vitest";

import { interfere } from "../../plugin";
import {
  finalized,
  holdFinalize,
  startReleaseApi,
  stopReleaseApi,
  stubReleaseEnv,
} from "./release-api.fixture";

beforeAll(() => {
  startReleaseApi();
});

afterEach(() => {
  vi.unstubAllEnvs();
});

afterAll(() => {
  stopReleaseApi();
});

test("uploads and removes source maps on every vite build --watch rebuild", async () => {
  expect.hasAssertions();

  const root = await mkdtemp(path.join(tmpdir(), "vite-watch-build-"));

  onTestFinished(async () => rm(root, { recursive: true, force: true }));

  stubReleaseEnv();

  const entry = path.join(root, "entry.js");

  await writeFile(entry, 'console.log("first");');

  const overlapping = Promise.withResolvers<undefined>();

  const rebuilding = Promise.withResolvers<undefined>();

  const waiting = Promise.withResolvers<undefined>();

  let renders = 0;

  const overlap: Plugin = {
    name: "overlapping-change",
    renderStart: {
      order: "post",
      async handler() {
        renders += 1;

        if (renders === 2) {
          await writeFile(entry, 'console.log("third");');
        }

        if (renders === 3) {
          rebuilding.resolve(undefined);

          await overlapping.promise;
        }
      },
    },
  };

  const distDir = path.join(root, "dist");

  interface Confirmed {
    chunk: string | undefined;
    files: string[];
  }

  let confirmed: PromiseWithResolvers<Confirmed> | undefined;

  const logger: Logger = {
    ...createLogger("silent"),
    info(message) {
      if (message.includes("waiting for the previous release")) {
        waiting.resolve(undefined);
      }

      if (message.includes("confirmed") && confirmed) {
        const files = readdirSync(distDir);

        const chunk = files.find((file) => file.endsWith(".js"));

        confirmed.resolve({
          chunk:
            chunk === undefined
              ? undefined
              : readFileSync(path.join(distDir, chunk), "utf8"),
          files,
        });

        confirmed = undefined;
      }
    },
  };

  async function nextOutput(
    trigger: () => Promise<void>,
    later: Promise<undefined> = Promise.resolve(undefined),
  ) {
    const pending = Promise.withResolvers<Confirmed>();

    confirmed = pending;

    await trigger();

    const { chunk, files } = await pending.promise;

    await later;

    expect(files.filter((file) => file.endsWith(".map"))).toStrictEqual([]);

    if (chunk === undefined) {
      throw new Error("Built chunk missing");
    }

    return chunk;
  }

  const first = await nextOutput(async () => {
    const watcher = await build({
      configFile: false,
      root,
      envDir: root,
      customLogger: logger,
      plugins: [interfere({ commitSha: "deadbeef12345678" }), overlap],
      build: {
        watch: {},
        rolldownOptions: {
          input: entry,
          output: { entryFileNames: "[name].js" },
        },
      },
    });

    if (!("close" in watcher)) {
      throw new Error("Expected a watcher");
    }

    onTestFinished(async () => {
      overlapping.resolve(undefined);

      await watcher.close();
    });
  });

  expect(first).not.toContain("sourceMappingURL");

  holdFinalize(Promise.race([rebuilding.promise, waiting.promise]));

  const second = await nextOutput(
    async () => writeFile(entry, 'console.log("second");'),
    rebuilding.promise,
  );

  expect(second).toContain("second");
  expect(second).not.toContain("sourceMappingURL");
  expect(finalized).toHaveLength(2);
});
