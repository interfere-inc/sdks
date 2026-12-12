import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { log } from "./logger.js";
import {
  readNextMajorVersion,
  supportsProductionCompileHook,
  warnIfActionErrorsSwallowed,
  warnIfPublicKeySet,
} from "./setup-warnings.js";
import { afterEach, expect, test, vi } from "vitest";

afterEach(() => {
  vi.restoreAllMocks();
});

test.each([
  { manifest: null, expected: null },
  { manifest: false, expected: null },
  { manifest: 16, expected: null },
  { manifest: "16.0.0", expected: null },
  { manifest: {}, expected: null },
  { manifest: { version: null }, expected: null },
  { manifest: { version: 16 }, expected: null },
  { manifest: { version: [] }, expected: null },
  { manifest: { version: "invalid" }, expected: null },
  { manifest: { version: "" }, expected: null },
  { manifest: { version: "16.0.0" }, expected: 16 },
  { manifest: { version: "15.3.0-canary.1" }, expected: 15 },
])(
  "reads an installed Next manifest: $manifest",
  async ({ manifest, expected }) => {
    const project = await mkdtemp(join(tmpdir(), "next-version-test-"));

    const packageDirectory = join(project, "node_modules", "next");

    try {
      await mkdir(packageDirectory, { recursive: true });

      await writeFile(
        join(packageDirectory, "package.json"),
        JSON.stringify(manifest),
      );

      expect(readNextMajorVersion(project)).toBe(expected);
    } finally {
      await rm(project, { recursive: true, force: true });
    }
  },
);

test("returns null outside a Next installation", async () => {
  const project = await mkdtemp(join(tmpdir(), "next-missing-test-"));

  try {
    expect(readNextMajorVersion(project)).toBeNull();
  } finally {
    await rm(project, { recursive: true, force: true });
  }
});

test.each([
  { version: "14.2.30", expected: false },
  { version: "15.3.9", expected: false },
  { version: "15.4.0", expected: true },
  { version: "15.5.28", expected: true },
  { version: "16.0.0", expected: true },
])(
  "detects the production compile hook in Next $version",
  async ({ version, expected }) => {
    const project = await mkdtemp(join(tmpdir(), "next-hook-test-"));

    const packageDirectory = join(project, "node_modules", "next");

    try {
      await mkdir(packageDirectory, { recursive: true });

      await writeFile(
        join(packageDirectory, "package.json"),
        JSON.stringify({ version }),
      );

      expect(supportsProductionCompileHook(project)).toBe(expected);
    } finally {
      await rm(project, { recursive: true, force: true });
    }
  },
);

test("assumes the production compile hook outside a Next installation", async () => {
  const project = await mkdtemp(join(tmpdir(), "next-hook-missing-test-"));

  try {
    expect(supportsProductionCompileHook(project)).toBe(true);
  } finally {
    await rm(project, { recursive: true, force: true });
  }
});

async function writeProject(files: Record<string, string>) {
  const root = await mkdtemp(join(tmpdir(), "next-actions-test-"));

  for (const [path, contents] of Object.entries(files)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- Fixture files are written in order before the check runs.
    await mkdir(join(root, path, ".."), { recursive: true });

    // oxlint-disable-next-line eslint/no-await-in-loop -- Fixture files are written in order before the check runs.
    await writeFile(join(root, path), contents);
  }

  return root;
}

const SAFE_ACTION_MANIFEST = JSON.stringify({
  dependencies: { "next-safe-action": "^8.0.0" },
});

test("warns when a next-safe-action client never reports its errors", async () => {
  const warn = vi.spyOn(log, "warn");

  const root = await writeProject({
    "package.json": SAFE_ACTION_MANIFEST,
    "lib/safe-action.ts":
      "export const client = createSafeActionClient({ handleServerError: (e) => e.message });",
    "node_modules/next-safe-action/index.js": "createSafeActionClient",
  });

  try {
    warnIfActionErrorsSwallowed(root);

    expect(warn).toHaveBeenCalledTimes(1);
    expect(JSON.stringify(warn.mock.calls[0])).toContain("lib/safe-action.ts");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test.each([
  {
    name: "a client that reports errors",
    files: {
      "package.json": SAFE_ACTION_MANIFEST,
      "lib/safe-action.ts":
        "createSafeActionClient({ handleServerError(e) { captureError(e); return e.message; } });",
    },
  },
  {
    name: "a project without next-safe-action",
    files: {
      "package.json": JSON.stringify({ dependencies: {} }),
      "lib/safe-action.ts": "createSafeActionClient({});",
    },
  },
])("stays quiet for $name", async ({ files }) => {
  const warn = vi.spyOn(log, "warn");

  const root = await writeProject(files);

  try {
    warnIfActionErrorsSwallowed(root);

    expect(warn).not.toHaveBeenCalled();
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test.each([
  { value: "interfere_pk_us_legacy", warnings: 1 },
  { value: "", warnings: 0 },
  { value: undefined, warnings: 0 },
])("a public key of $value warns $warnings times", ({ value, warnings }) => {
  const warn = vi.spyOn(log, "warn");

  warnIfPublicKeySet({ INTERFERE_PUBLIC_KEY: value });

  expect(warn).toHaveBeenCalledTimes(warnings);
});
