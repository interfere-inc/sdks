import { syncBuiltinESMExports } from "node:module";
import { basename } from "node:path";
import process from "node:process";
import { afterAll, afterEach } from "vitest";
import { guardSpawner } from "./guarded-spawner.ts";
import type { Spawner } from "./guarded-spawner.ts";

interface BrowserClassState {
  active: boolean;
  violations: string[];
}

declare global {
  var interfereBrowserClassGuard: BrowserClassState | undefined;
}

// WARNING: the state lives on globalThis because a CommonJS dependency (Playwright among them) can keep a guarded launcher from an earlier test file in the same process, and it must still see whether an integration file is running now.
const state = globalThis.interfereBrowserClassGuard ?? {
  active: false,
  violations: [],
};

globalThis.interfereBrowserClassGuard = state;

const childProcess = process.getBuiltinModule("node:child_process");

const launchers = {
  spawn: childProcess.spawn,
  spawnSync: childProcess.spawnSync,
  exec: childProcess.exec,
  execSync: childProcess.execSync,
  execFile: childProcess.execFile,
  execFileSync: childProcess.execFileSync,
};

const chromiumExecutable =
  /^(?:chrome|chromium|chromium-browser|google-chrome(?:-stable)?|headless_shell|chrome-headless-shell)(?:\.exe)?$/iu;

const shellWord = /^\s*(?:"(?<double>[^"]+)"|'(?<single>[^']+)'|(?<bare>\S+))/u;

function executableOf(name: string, command: string) {
  if (name !== "exec" && name !== "execSync") {
    return command;
  }

  const word = shellWord.exec(command)?.groups;

  return word?.["double"] ?? word?.["single"] ?? word?.["bare"] ?? command;
}

function origin() {
  return (new Error("origin").stack ?? "")
    .split("\n")
    .filter(
      (line) =>
        !line.includes("isolation/browser-class-guard.ts") &&
        !line.includes("isolation/guarded-spawner.ts"),
    )
    .slice(1, 7)
    .join("\n");
}

function guardedLauncher(name: string, original: Spawner) {
  return guardSpawner(original, (args) => {
    const command = String(args[0]);

    if (
      !state.active ||
      !chromiumExecutable.test(basename(executableOf(name, command)))
    ) {
      return;
    }

    const call = `${name}(${command})`;

    state.violations.push(
      `Blocked ${call} in an integration test\n${origin()}`,
    );

    throw Object.assign(
      new Error(
        `Blocked ${call}: Chromium launches only from a *.chromium.test.ts file in a chromium() project, which CI runs in the isolated workers-chromium leg where containers start before any browser`,
      ),
      { code: "ERR_TEST_BROWSER_OUTSIDE_CLASS" },
    );
  });
}

function install() {
  Object.assign(childProcess, {
    spawn: guardedLauncher("spawn", launchers.spawn),
    spawnSync: guardedLauncher("spawnSync", launchers.spawnSync),
    exec: guardedLauncher("exec", launchers.exec),
    execSync: guardedLauncher("execSync", launchers.execSync),
    execFile: guardedLauncher("execFile", launchers.execFile),
    execFileSync: guardedLauncher("execFileSync", launchers.execFileSync),
  });

  syncBuiltinESMExports();

  state.active = true;
}

function restore() {
  state.active = false;

  Object.assign(childProcess, launchers);

  syncBuiltinESMExports();
}

/**
 * Returns and clears the Chromium launches the browser-class guard blocked in
 * an integration project since the last drain.
 */
export function drainBrowserOutsideClass() {
  return state.violations.splice(0);
}

/**
 * Fails when an integration test launched Chromium, which belongs in a
 * `*.chromium.test.ts` file, even if the code under test swallowed the error.
 */
export function assertNoBrowserOutsideClass() {
  const found = drainBrowserOutsideClass();

  if (found.length > 0) {
    throw new Error(
      `An integration test launched Chromium outside a *.chromium.test.ts file:\n${found.join("\n")}`,
    );
  }
}

install();

afterEach(assertNoBrowserOutsideClass);

afterAll(() => {
  restore();

  assertNoBrowserOutsideClass();
});
