import { releaseSlugSchema } from "@interfere/types/releases/slug";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import {
  RELEASE_SLUG,
  createReleaseFixture,
  releaseRequests,
  withTempProject,
} from "../../../test/fixtures/build.js";
import { runBuildPipeline } from "./pipeline.js";

const SECRET = "resolved-server-secret-canary";

const metadata = {
  apiKey: "interfere_ak_test_123",
  apiUrl: "https://in.example.com",
  buildId: "abc123def4567890abc123def4567890abc123de",
  environment: "staging",
  ignoreSourceMaps: ["**/webpack-runtime.js*", "**/private/**"],
  purgeSourceMaps: true,
  releaseSlug: releaseSlugSchema.parse(RELEASE_SLUG),
  uploadSourceMaps: true,
};

function writeServerChunk(projectDir: string, name: string) {
  const chunk = path.join(projectDir, ".next/server", name);
  const source = `const key = "${SECRET}";`;

  mkdirSync(path.dirname(chunk), { recursive: true });

  writeFileSync(
    chunk,
    `${source}\n//# sourceMappingURL=${path.basename(name)}.map`,
  );

  writeFileSync(
    `${chunk}.map`,
    JSON.stringify({
      mappings: "",
      sources: [name],
      sourcesContent: [source],
      version: 3,
    }),
  );

  return `${chunk}.map`;
}

beforeEach(() => {
  vi.stubEnv("TURBOPACK", undefined);
});

afterEach(() => {
  vi.restoreAllMocks();

  vi.unstubAllEnvs();
});

test("uploads no map matching sourceMaps.ignore, and still purges the ignored maps", async () => {
  expect.hasAssertions();

  await withTempProject("pipeline-ignore-", async (projectDir) => {
    const { map } = createReleaseFixture(projectDir);
    const runtime = writeServerChunk(projectDir, "webpack-runtime.js");
    const ignored = writeServerChunk(projectDir, "app/private/page.js");

    await expect(
      runBuildPipeline({ distDir: ".next", projectDir }, metadata),
    ).resolves.toMatchObject({ accepted: true, fileCount: 1 });

    const sign = releaseRequests.find((request) =>
      new URL(request.url).pathname.endsWith("/sign"),
    );

    await expect(sign?.json()).resolves.toMatchObject({
      files: [{ path: "_next/static/chunks/app.js.map" }],
    });

    expect(
      releaseRequests.filter((request) => request.method === "PUT"),
    ).toHaveLength(1);

    expect(
      [map, runtime, ignored].filter((file) => existsSync(file)),
    ).toStrictEqual([]);
  });
});
