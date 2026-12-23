import { mkdtemp, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { PassThrough } from "node:stream";
import { text } from "node:stream/consumers";
import { beforeAll, expect, test } from "vitest";
import { createVitest } from "vitest/node";
import { githubReporters } from "./reporting.ts";

let output: string;
let expectedPath: string;

beforeAll(async () => {
  const directory = await realpath(
    await mkdtemp(join(tmpdir(), "github-annotations-")),
  );

  const file = join(directory, "checkout.test.ts");

  const repository = fileURLToPath(
    new URL("../../../../../..", import.meta.url),
  );

  const { exitCode } = process;

  try {
    await symlink(
      fileURLToPath(new URL("../../node_modules", import.meta.url)),
      join(directory, "node_modules"),
      "dir",
    );

    await writeFile(
      file,
      [
        'import { expect, test } from "vitest";',
        'test("checkout, retries", () => {',
        "  expect(2).toBe(1);",
        "});",
      ].join("\n"),
    );

    const stdout = new PassThrough();

    const runner = await createVitest(
      {
        root: directory,
        config: false,
        watch: false,
        reporters: githubReporters("123"),
        fsModuleCache: false,
        coverage: { enabled: false },
      },
      {},
      { stdout },
    );

    try {
      await runner.start();

      stdout.end();

      output = await text(stdout);

      expectedPath = relative(repository, file).replaceAll("\\", "/");
    } finally {
      await runner.close();
    }
  } finally {
    process.exitCode = exitCode;

    await rm(directory, { recursive: true, force: true });
  }
});

test("reports a failing assertion with the repository path and line from a package run", () => {
  expect(output).toContain(`::error file=${expectedPath},`);
  expect(output).toContain("checkout%2C retries");
  expect(output).toContain("line=3,");
  expect(output).toContain("AssertionError");
});

test("keeps local runs free of GitHub workflow commands", () => {
  expect(githubReporters(undefined)).toStrictEqual([]);
});
