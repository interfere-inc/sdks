/* oxlint-disable unicorn/prefer-number-coercion */
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";

import { log } from "./logger.js";

const SERVER_INSTRUMENTATION_FILES = [
  "instrumentation.ts",
  "instrumentation.tsx",
  "instrumentation.js",
  "instrumentation.jsx",
  "src/instrumentation.ts",
  "src/instrumentation.tsx",
  "src/instrumentation.js",
  "src/instrumentation.jsx",
] as const;

function hasServerInstrumentation(projectDir: string) {
  return SERVER_INSTRUMENTATION_FILES.some((c) =>
    existsSync(path.resolve(projectDir, c)),
  );
}

/**
 * Best-effort warning when the customer set `INTERFERE_API_KEY` but never
 * created `instrumentation.ts`. Server-side tracing then silently does
 * nothing — that's surprising and there's no other place we get to tell
 * them. Never blocks the build: some customers genuinely don't want
 * server-side tracing.
 */
export function warnIfServerInstrumentationMissing(projectDir: string) {
  if (hasServerInstrumentation(projectDir)) {
    return;
  }

  log.warn("No instrumentation.ts found", [
    "Server-side traces will be skipped. To enable, create instrumentation.ts at the project root with:",
    "  export { register } from '@interfere/next/instrumentation';",
  ]);
}

/** Warns once when the retired `INTERFERE_PUBLIC_KEY` is still set; builds bake a release token instead. */
export function warnIfPublicKeySet(
  env: Readonly<Record<string, string | undefined>>,
) {
  if (!env["INTERFERE_PUBLIC_KEY"]) {
    return;
  }

  log.warn("INTERFERE_PUBLIC_KEY is no longer used", [
    "The build bakes a release token into the browser bundle, so this variable is ignored.",
    "Remove INTERFERE_PUBLIC_KEY; INTERFERE_API_KEY is the only credential Interfere needs.",
  ]);
}

const SOURCE_EXTENSIONS = /\.(?:[cm]?[jt]sx?)$/u;

const SKIPPED_DIRECTORIES = new Set([
  "node_modules",
  "dist",
  "build",
  "out",
  "coverage",
]);

const MAX_SCANNED_FILES = 5000;

const MAX_SCANNED_BYTES = 512 * 1024;

function declaresDependency(projectDir: string, name: string) {
  try {
    const manifest: unknown = JSON.parse(
      readFileSync(path.join(projectDir, "package.json"), "utf8"),
    );

    if (!(manifest instanceof Object)) {
      return false;
    }

    const dependencies =
      "dependencies" in manifest ? manifest.dependencies : undefined;

    const devDependencies =
      "devDependencies" in manifest ? manifest.devDependencies : undefined;

    return [dependencies, devDependencies].some(
      (declared) => declared instanceof Object && Object.hasOwn(declared, name),
    );
  } catch {
    return false;
  }
}

function* sourceFiles(projectDir: string) {
  const pending = [projectDir];
  let scanned = 0;

  while (pending.length > 0 && scanned < MAX_SCANNED_FILES) {
    const directory = pending.pop() ?? projectDir;

    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (entry.name.startsWith(".") || SKIPPED_DIRECTORIES.has(entry.name)) {
        continue;
      }

      const entryPath = path.join(directory, entry.name);

      if (entry.isDirectory()) {
        pending.push(entryPath);
      } else if (entry.isFile() && SOURCE_EXTENSIONS.test(entry.name)) {
        scanned += 1;

        yield entryPath;
      }
    }
  }
}

/**
 * Warns when a `next-safe-action` client never calls `captureError`: the
 * library catches every error an action throws, so Next.js and Interfere
 * never see it. Best effort and bounded; never fails the build.
 */
export function warnIfActionErrorsSwallowed(projectDir: string) {
  try {
    if (!declaresDependency(projectDir, "next-safe-action")) {
      return;
    }

    const unreported: string[] = [];

    for (const file of sourceFiles(projectDir)) {
      if (statSync(file).size > MAX_SCANNED_BYTES) {
        continue;
      }

      const source = readFileSync(file, "utf8");

      if (
        source.includes("createSafeActionClient(") &&
        !source.includes("captureError")
      ) {
        unreported.push(path.relative(projectDir, file));
      }
    }

    if (unreported.length === 0) {
      return;
    }

    log.warn("Server action errors are not reported", [
      "next-safe-action catches every error an action throws, so Interfere never sees it.",
      'Call captureError(error) from "@interfere/next/server" in handleServerError in:',
      ...unreported.toSorted().map((file) => `  ${file}`),
    ]);
  } catch {
    return;
  }
}

/**
 * Reads the customer's installed `next` package version. Returns `null` if
 * Next isn't resolvable from `projectDir` (e.g. running outside a Next app),
 * in which case callers should skip version-conditional behaviour.
 */
export function readNextMajorVersion(projectDir: string) {
  return readNextVersion(projectDir)?.major ?? null;
}

const PRODUCTION_COMPILE_HOOK_MIN_VERSION = { major: 15, minor: 4 } as const;

/** `compiler.runAfterProductionCompile` first shipped in Next 15.4.0 and runs after both Webpack and Turbopack builds. */
export function supportsProductionCompileHook(projectDir: string) {
  const version = readNextVersion(projectDir);

  if (version === null) {
    return true;
  }

  return version.major === PRODUCTION_COMPILE_HOOK_MIN_VERSION.major
    ? version.minor >= PRODUCTION_COMPILE_HOOK_MIN_VERSION.minor
    : version.major > PRODUCTION_COMPILE_HOOK_MIN_VERSION.major;
}

function readNextVersion(projectDir: string) {
  try {
    const require = createRequire(`${projectDir}/_`);
    const pkg: unknown = require("next/package.json");

    if (
      pkg === null || // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Customer-installed package manifests are arbitrary JSON; only objects can contain a version field.
      typeof pkg !== "object" ||
      !("version" in pkg) ||
      // oxlint-disable-next-line anti-slop/no-runtime-typeof -- A package version must be a string before splitting its major component; numeric JSON versions are not coerced.
      typeof pkg.version !== "string"
    ) {
      return null;
    }

    const [majorPart, minorPart] = pkg.version.split(".");
    const major = Number.parseInt(majorPart ?? "", 10);
    const minor = Number.parseInt(minorPart ?? "", 10);

    if (!Number.isFinite(major)) {
      return null;
    }

    return { major, minor: Number.isFinite(minor) ? minor : 0 };
  } catch {
    return null;
  }
}
