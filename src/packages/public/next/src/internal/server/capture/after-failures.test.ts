import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { expect, test } from "vitest";

import { AFTER_FAILURE_MESSAGES } from "./after-failures.js";

test("matches the messages the installed Next.js logs for after() failures", async () => {
  expect.assertions(2);

  const require = createRequire(import.meta.url);

  const source = await readFile(
    require.resolve("next/dist/server/after/after-context.js"),
    "utf8",
  );

  for (const message of AFTER_FAILURE_MESSAGES) {
    expect(source).toContain(message.replaceAll("`", "\\`"));
  }
});
