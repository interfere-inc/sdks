import childProcess, { exec, execFile, execFileSync } from "node:child_process";
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";
import { promisify } from "node:util";
import { afterAll, beforeAll, expect, test } from "vitest";
import {
  assertNoBrowserOutsideClass,
  drainBrowserOutsideClass,
} from "./browser-class-guard.ts";

const directory = mkdtempSync(join(tmpdir(), "browser-class-guard-"));

const executable = (name: string) => {
  const path = join(directory, name);

  writeFileSync(path, "#!/bin/sh\nexit 0\n");

  chmodSync(path, 0o755);

  return path;
};

const headlessShell = executable("headless_shell");

const chrome = executable("chrome");

const chromium = executable("chromium");

const launches = [
  ["spawn", () => childProcess.spawn(headlessShell, ["--headless"])],
  ["spawnSync", () => childProcess.spawnSync(chrome, ["--headless"])],
  ["execFile", () => childProcess.execFile(chromium, ["--headless"])],
  ["execFileSync", () => execFileSync(headlessShell, ["--headless"])],
  ["exec", () => childProcess.exec(`${chrome} --headless=new`)],
  ["execSync", () => childProcess.execSync(`"${chromium}" --headless`)],
] as const;

const launchChrome = () => execFileSync(chrome);

const startNode = () =>
  childProcess.spawnSync(process.execPath, ["--version"], {
    encoding: "utf8",
  });

let started: ReturnType<typeof startNode> | undefined;

beforeAll(() => {
  started = startNode();
});

afterAll(() => rmSync(directory, { recursive: true, force: true }));

test.each(launches)(
  "refuses a Chromium launch through %s before the browser starts",
  (name, launch) => {
    expect(launch).toThrow(
      expect.objectContaining({ code: "ERR_TEST_BROWSER_OUTSIDE_CLASS" }),
    );

    expect(drainBrowserOutsideClass()).toStrictEqual([
      expect.stringContaining(`Blocked ${name}(`),
    ]);
  },
);

test.each([
  ["execFile", async () => promisify(execFile)(chromium, ["--headless"])],
  ["exec", async () => promisify(exec)(`${chrome} --headless=new`)],
] as const)(
  "refuses a Chromium launch through promisified %s before the browser starts",
  async (name, launch) => {
    await expect(launch()).rejects.toMatchObject({
      code: "ERR_TEST_BROWSER_OUTSIDE_CLASS",
    });

    expect(drainBrowserOutsideClass()).toStrictEqual([
      expect.stringContaining(`Blocked ${name}(`),
    ]);
  },
);

test("still lets an integration test start any other process", () => {
  expect(started).toMatchObject({ status: 0 });

  expect(drainBrowserOutsideClass()).toStrictEqual([]);
});

test("fails the test that left a Chromium launch behind", () => {
  expect(launchChrome).toThrow(
    expect.objectContaining({ code: "ERR_TEST_BROWSER_OUTSIDE_CLASS" }),
  );

  expect(() => assertNoBrowserOutsideClass()).toThrow(
    /\*\.chromium\.test\.ts/u,
  );

  expect(drainBrowserOutsideClass()).toStrictEqual([]);
});
