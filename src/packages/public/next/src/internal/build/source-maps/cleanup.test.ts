import { existsSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "vitest";

import { cleanupBuildSourceMaps } from "./cleanup.js";

test("strips the reference from JS and CSS chunks when their maps are deleted", async () => {
  const projectDir = await mkdtemp(join(tmpdir(), "next-cleanup-"));

  try {
    const chunks = join(projectDir, ".next/static/chunks");

    await mkdir(chunks, { recursive: true });

    await writeFile(
      join(chunks, "17lqyfp1s05ft.js"),
      "a();\n//# sourceMappingURL=17lqyfp1s05ft.js.map\n",
    );

    await writeFile(join(chunks, "17lqyfp1s05ft.js.map"), "{}");

    await writeFile(
      join(chunks, "35a37qgwg6yax.css"),
      ".a{color:red}\n/*# sourceMappingURL=35a37qgwg6yax.css.map */\n",
    );

    await writeFile(join(chunks, "35a37qgwg6yax.css.map"), "{}");

    await expect(
      cleanupBuildSourceMaps({ distDir: ".next", projectDir }, []),
    ).resolves.toStrictEqual([]);

    expect(existsSync(join(chunks, "17lqyfp1s05ft.js.map"))).toBe(false);
    expect(existsSync(join(chunks, "35a37qgwg6yax.css.map"))).toBe(false);

    expect(
      readFileSync(join(chunks, "17lqyfp1s05ft.js"), "utf8"),
    ).not.toContain("sourceMappingURL");

    expect(readFileSync(join(chunks, "35a37qgwg6yax.css"), "utf8")).toBe(
      ".a{color:red}",
    );
  } finally {
    await rm(projectDir, { force: true, recursive: true });
  }
});
