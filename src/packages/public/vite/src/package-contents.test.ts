import { readFile, readdir } from "node:fs/promises";
import { expect, test } from "vitest";

const dist = new URL("../dist/", import.meta.url);

test("builds without test helpers or their bundled dependencies", async () => {
  const files = await readdir(dist, { recursive: true });

  expect(files).toContain("tanstack-start.mjs");

  expect(
    files.filter((file) =>
      /node_modules|\.(?:test-utils|fixture)\./u.test(file),
    ),
  ).toStrictEqual([]);
});

test("keeps Node built-ins out of the runtime chunk that browser entries share", async () => {
  const runtime = await readFile(
    new URL("_virtual/_rolldown/runtime.mjs", dist),
    "utf8",
  );

  expect(runtime).not.toContain("node:");
});
