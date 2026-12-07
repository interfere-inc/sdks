import { glob } from "node:fs/promises";
import { expect, test } from "vitest";

import { sdkBrowserInclude } from "./vitest.sdk-browser.config.ts";

async function matches(pattern: string) {
  const files: string[] = [];

  for await (const file of glob(pattern, { cwd: import.meta.dirname })) {
    files.push(file);
  }

  return files;
}

test("every sdk-browser include pattern matches a test file", async () => {
  const counts = await Promise.all(
    sdkBrowserInclude.map(async (pattern) => ({
      pattern,
      count: (await matches(pattern)).length,
    })),
  );

  expect(counts.filter(({ count }) => count === 0)).toStrictEqual([]);
});

test("the sdk-browser project selects the errors storm test", async () => {
  const selected = (
    await Promise.all(
      sdkBrowserInclude.map(async (pattern) => matches(pattern)),
    )
  ).flat();

  expect(selected).toContain("src/plugins/errors.storm.browser.test.ts");
});
