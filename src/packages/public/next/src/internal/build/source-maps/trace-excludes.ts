import type { NextConfig } from "next";

export function excludePurgedServerMapsFromTraces(
  purge: boolean,
  existing: NextConfig["outputFileTracingExcludes"],
  distDir: string,
) {
  if (!purge) {
    return existing;
  }

  return {
    ...existing,
    "*": [...(existing?.["*"] ?? []), `${distDir}/server/**/*.map`],
  };
}
