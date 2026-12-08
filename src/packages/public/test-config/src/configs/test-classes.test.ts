import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, test } from "vitest";
import type { ViteUserConfig } from "vitest/config";
import { chromium, integration } from "./integration.ts";
import { node } from "./node.ts";

let root: string;

beforeEach(async () => {
  root = await mkdtemp(join(tmpdir(), "test-classes-"));
});

afterEach(async () => {
  await rm(root, { recursive: true, force: true });
});

async function budgets(json: string) {
  await writeFile(join(root, "test-budgets.json"), json);
}

test("a unit project runs every plain test file in process, behind both guards", () => {
  const { test: unit }: ViteUserConfig = node({ root });

  expect(unit?.include).toStrictEqual(["**/*.test.{ts,tsx}"]);

  expect(unit?.exclude).toContain("**/*.integration.test.{ts,tsx}");

  expect(unit?.exclude).toContain("**/*.worker.test.ts");

  expect(unit?.exclude).toContain("**/*.browser.test.{ts,tsx}");

  expect(unit?.setupFiles).toStrictEqual([
    expect.stringMatching(/network\/node-network-guard\.ts$/u),
    expect.stringMatching(/isolation\/unit-isolation\.ts$/u),
  ]);

  expect(unit?.provide).toMatchObject({ testClass: "unit" });

  expect(unit?.testTimeout).toBeUndefined();
});

test("an integration project selects only integration files, behind the network guard alone", () => {
  const { test: suite }: ViteUserConfig = integration(
    { resources: ["postgres"] },
    { root },
  );

  expect(suite?.include).toStrictEqual(["**/*.integration.test.{ts,tsx}"]);

  expect(suite?.setupFiles).toStrictEqual([
    expect.stringMatching(/network\/node-network-guard\.ts$/u),
    expect.stringMatching(/isolation\/browser-class-guard\.ts$/u),
  ]);

  expect(suite?.provide).toMatchObject({
    testClass: "integration",
    testResources: ["postgres"],
  });
});

test("an integration project without a measured budget keeps vitest's defaults", () => {
  const { test: suite }: ViteUserConfig = integration({}, { root });

  expect(suite?.testTimeout).toBeUndefined();

  expect(suite?.hookTimeout).toBeUndefined();

  expect(suite?.provide).toMatchObject({ testResources: [] });
});

test("an integration project that names no root fails the config load, so a run from the repository root cannot silently lose its package's measured budget", () => {
  expect(() => integration({}, {})).toThrow(/root: import\.meta\.dirname/u);

  expect(() => integration({})).toThrow(/root: import\.meta\.dirname/u);
});

test("an integration project takes twice its measured p99, rounded up to a second", async () => {
  await budgets(
    JSON.stringify({
      integration: {
        testP99Ms: 4204,
        hookP99Ms: 28_100,
        tests: 812,
        files: 140,
        runs: 14,
        from: "2026-11-23",
        to: "2026-12-07",
      },
    }),
  );

  const { test: suite }: ViteUserConfig = integration({}, { root });

  expect(suite?.testTimeout).toBe(9000);

  expect(suite?.hookTimeout).toBe(57_000);
});

test("a measured p99 under vitest's defaults never lowers them", async () => {
  await budgets(
    JSON.stringify({
      integration: {
        testP99Ms: 900,
        hookP99Ms: 1200,
        tests: 40,
        files: 6,
        runs: 14,
        from: "2026-11-23",
        to: "2026-12-07",
      },
    }),
  );

  const { test: suite }: ViteUserConfig = integration({}, { root });

  expect(suite?.testTimeout).toBe(5000);

  expect(suite?.hookTimeout).toBe(10_000);
});

test("a unit project never takes a budget, measured or not", async () => {
  await budgets(
    JSON.stringify({
      integration: {
        testP99Ms: 4204,
        hookP99Ms: 28_100,
        tests: 812,
        files: 140,
        runs: 14,
        from: "2026-11-23",
        to: "2026-12-07",
      },
    }),
  );

  const { test: unit }: ViteUserConfig = node({ root });

  expect(unit?.testTimeout).toBeUndefined();

  expect(unit?.hookTimeout).toBeUndefined();
});

test("a budget file that is not a measurement fails the config load and names the file", async () => {
  await budgets(JSON.stringify({ integration: { testTimeout: 60_000 } }));

  expect(() => integration({}, { root })).toThrow(/test-budgets\.json/u);
});

test("a unit project still runs package-local suffixes such as .native and .sql", () => {
  const { test: unit }: ViteUserConfig = node({ root });

  expect(unit?.exclude).not.toContainEqual(expect.stringContaining(".native."));

  expect(unit?.exclude).not.toContainEqual(expect.stringContaining(".sql."));
});

test("a unit project leaves chromium files to their own project", () => {
  const { test: unit }: ViteUserConfig = node({ root });

  expect(unit?.exclude).toContain("**/*.chromium.test.{ts,tsx}");
});

test("an integration project whose include a config widens still leaves chromium, worker and browser files to their own projects", () => {
  const { test: suite }: ViteUserConfig = integration(
    {},
    { root, test: { include: ["test/fixtures/**/*.test.ts"] } },
  );

  expect(suite?.exclude).toContain("**/*.chromium.test.{ts,tsx}");

  expect(suite?.exclude).toContain("**/*.worker.test.ts");

  expect(suite?.exclude).toContain("**/*.browser.test.{ts,tsx}");
});

test("an integration project selects the integration files of a package that has no database", () => {
  const { test: suite }: ViteUserConfig = integration(
    {},
    { root, test: { name: "integration" } },
  );

  expect(suite?.include).toStrictEqual(["**/*.integration.test.{ts,tsx}"]);

  expect(suite?.name).toBe("integration");
});

test("a chromium project may launch Chromium, so it carries no browser-class guard", () => {
  const { test: suite }: ViteUserConfig = chromium({}, { root });

  expect(suite?.include).toStrictEqual(["**/*.chromium.test.ts"]);

  expect(suite?.setupFiles).toStrictEqual([
    expect.stringMatching(/network\/node-network-guard\.ts$/u),
  ]);
});
