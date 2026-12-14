import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";

const EDGE_ENTRIES = [
  "runtime.ts",
  "ownership.ts",
  "contain.ts",
  "contained-span-processor.ts",
];

function reachable(entry: string) {
  const seen = new Set<string>();
  const pending = [entry];

  while (pending.length > 0) {
    const file = pending.pop() ?? entry;

    if (!seen.has(file)) {
      seen.add(file);

      const source = readFileSync(join(import.meta.dirname, file), "utf8");

      for (const { groups } of source.matchAll(
        /^(?:import|export)\s[^;]*?from\s+"\.\/(?<module>[^"]+)\.js";/gmu,
      )) {
        pending.push(`${groups?.["module"] ?? ""}.ts`);
      }
    }
  }

  return [...seen];
}

test.each(EDGE_ENTRIES)(
  "%s reaches no Node-only module, so Edge bundles that import it build",
  (entry) => {
    const nodeImports = reachable(entry).filter((file) =>
      /^(?:import|export)\s[^;]*?from\s+"node:/mu.test(
        readFileSync(join(import.meta.dirname, file), "utf8"),
      ),
    );

    expect(nodeImports).toStrictEqual([]);
  },
);
