import { access, readFile, readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { afterAll, beforeAll, expect, test } from "vitest";
import * as z from "zod";
import { application } from "@interfere/test-utils/vitest/packed-application";
import { receiver } from "@interfere/test-utils/vitest/telemetry-receiver";

const trace = z.object({ files: z.array(z.string()) });

let collector: Awaited<ReturnType<typeof receiver>>;
let app: Awaited<ReturnType<typeof application>>;
let distFiles: string[];

beforeAll(async () => {
  collector = await receiver();

  app = await application(`${import.meta.dirname}/..`, [
    "@interfere/next",
    "next",
    "react",
    "react-dom",
    "typescript",
    "@types/node",
    "@types/react",
    "@types/react-dom",
  ]);

  await app.copyFixture("acceptance");

  await app.buildNext(
    {
      INTERFERE_API_KEY: "interfere_secret_us_source_map_traces",
      INTERFERE_API_URL: collector.url,
      INTERFERE_SOURCE_ID: "0123456789abcdef0123456789abcdef01234567",
      INTERFERE_ENVIRONMENT: "preview",
    },
    "webpack",
  );

  distFiles = await readdir(join(app.root, ".next"), { recursive: true });
}, 240_000);

afterAll(async () => {
  await app.close();

  await collector.close();
});

async function missing(path: string) {
  try {
    await access(path);

    return false;
  } catch {
    return true;
  }
}

test("every file a Webpack build traces for deployment still exists after source maps are purged", async () => {
  const traces = distFiles.filter((file) => file.endsWith(".nft.json"));

  expect(traces).not.toStrictEqual([]);

  const traced = await Promise.all(
    traces.map(async (file) => {
      const absolute = join(app.root, ".next", file);

      const { files } = trace.parse(
        JSON.parse(await readFile(absolute, "utf8")),
      );

      return files.map((entry) => resolve(dirname(absolute), entry));
    }),
  );

  const unique = [...new Set(traced.flat())];

  const absent = (
    await Promise.all(
      unique.map(async (path) => ((await missing(path)) ? [path] : [])),
    )
  ).flat();

  expect(absent).toStrictEqual([]);
});

test("a Webpack build leaves no source maps in its output", () => {
  expect(distFiles.filter((file) => file.endsWith(".map"))).toStrictEqual([]);
});
