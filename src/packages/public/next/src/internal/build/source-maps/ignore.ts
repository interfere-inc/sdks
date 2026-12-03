import { Minimatch } from "minimatch";

import { relative } from "node:path";

import type { SourceMapFile } from "./discover.js";

export function uploadableSourceMaps(
  files: readonly SourceMapFile[],
  projectDir: string,
  globs: readonly string[],
) {
  const matchers = globs.map((glob) => new Minimatch(glob, { dot: true }));

  const ignored = (absolute: string) => {
    const path = relative(projectDir, absolute).replaceAll("\\", "/");

    return matchers.some((matcher) => matcher.match(path));
  };

  return files.filter(
    (file) =>
      ![file.absolute, ...file.chunkAbsolutes].some((path) => ignored(path)),
  );
}
