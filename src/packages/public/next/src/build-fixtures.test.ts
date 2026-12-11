import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { afterAll, expect, test } from "vitest";

import { withTempProject } from "../test/fixtures/build.js";
import { webpackCompiler, webpackContext } from "../test/fixtures/webpack.js";

const require = createRequire(import.meta.url);
const originalDirectory = process.cwd();
const resume = Promise.withResolvers<undefined>();
let pending: Promise<void>;
let abandonedDirectory: string;

afterAll(async () => {
  resume.resolve(undefined);

  await pending;

  process.chdir(originalDirectory);
});

test("completion fixtures apply customer plugins without loading the bundling pipeline", () => {
  expect.hasAssertions();

  const applied: string[] = [];

  const compiler = webpackCompiler({
    mode: "none",
    plugins: [
      function customer(instance) {
        expect(this).toBe(instance);

        applied.push("function");
      },
      { apply: () => applied.push("object") },
    ],
  });

  expect(compiler.context).toBe(originalDirectory);
  expect(applied).toStrictEqual(["function", "object"]);

  expect(
    require.cache[require.resolve("webpack/lib/config/WebpackOptionsApply")],
  ).toBeUndefined();
});

test("webpack context supplies Next defaults for the requested project", async () => {
  const context = await webpackContext(originalDirectory);

  expect(context.dir).toBe(originalDirectory);
  expect(context.dev).toBe(true);
  expect(context.isServer).toBe(false);
  expect(context.config.distDir).toStrictEqual(expect.any(String));
});

test.fails("finishes while a temporary project callback is still pending", () => {
  pending = withTempProject("next-abandoned-", async (directory) => {
    abandonedDirectory = directory;

    process.chdir(directory);

    await resume.promise;
  });

  expect("callback still pending").toBe("test completed");
});

test("releases the abandoned directory before the next test and ignores late cleanup", async () => {
  expect.hasAssertions();

  expect(process.cwd()).toBe(originalDirectory);
  expect(existsSync(abandonedDirectory)).toBe(false);

  await withTempProject("next-following-", async (directory) => {
    process.chdir(directory);

    resume.resolve(undefined);

    await pending;

    expect(process.cwd()).toBe(directory);
    expect(existsSync(directory)).toBe(true);
  });

  expect(process.cwd()).toBe(originalDirectory);
});
