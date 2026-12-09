import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { text } from "node:stream/consumers";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, test } from "vitest";

const directory = mkdtempSync(join(tmpdir(), "vitest-testcontainers-"));
const cli = fileURLToPath(new URL("cli.ts", import.meta.url));
const config = join(directory, "vitest.config.mts");

const cleared = new Set([
  "TESTCONTAINERS_RYUK_DISABLED",
  "TESTCONTAINERS_RYUK_RECONNECTION_TIMEOUT",
  "VITEST_PACKAGE_ARGS",
  "VITEST_SELECTION",
]);

beforeAll(() => {
  mkdirSync(join(directory, "node_modules"));

  symlinkSync(
    fileURLToPath(new URL(".", import.meta.resolve("vitest/package.json"))),
    join(directory, "node_modules/vitest"),
  );

  writeFileSync(
    config,
    `export default { test: { globals: true, include: ["*.test.ts"] } };`,
  );

  writeFileSync(
    join(directory, "session.test.ts"),
    `import { writeFileSync } from "node:fs";
test("records the Ryuk reconnection timeout", () => {
  writeFileSync(process.env.RYUK_TIMEOUT_OUTPUT, process.env.TESTCONTAINERS_RYUK_RECONNECTION_TIMEOUT ?? "unset");
});`,
  );
});

afterAll(() => rmSync(directory, { recursive: true, force: true }));

async function reconnectionTimeout(override: string | undefined) {
  const output = join(directory, `${randomUUID()}.txt`);

  const environment: NodeJS.ProcessEnv = {
    ...Object.fromEntries(
      Object.entries(process.env).filter(([name]) => !cleared.has(name)),
    ),
    VITEST_ARGS: "[]",
    RYUK_TIMEOUT_OUTPUT: output,
  };

  if (override !== undefined) {
    environment["TESTCONTAINERS_RYUK_RECONNECTION_TIMEOUT"] = override;
  }

  const child = spawn(
    process.execPath,
    [cli, "run", "--maxWorkers=1", "--config", config],
    { cwd: directory, env: environment, stdio: ["ignore", "pipe", "pipe"] },
  );

  try {
    const closed = new Promise<number | null>((resolve) => {
      child.once("close", resolve);
    });

    const [, stderr] = await Promise.all([
      text(child.stdout),
      text(child.stderr),
    ]);

    const status = await closed;

    return { status, stderr, value: readFileSync(output, "utf8") };
  } finally {
    child.kill("SIGKILL");
  }
}

describe("a test run that does not set the Ryuk reconnection timeout", () => {
  let result: Awaited<ReturnType<typeof reconnectionTimeout>>;

  beforeAll(async () => {
    result = await reconnectionTimeout(undefined);
  });

  test("does not widen the Ryuk reconnection timeout", () => {
    expect(result.status, result.stderr).toBe(0);
    expect(result.value).toBe("unset");
  });
});

describe("a test run that sets the Ryuk reconnection timeout", () => {
  let result: Awaited<ReturnType<typeof reconnectionTimeout>>;

  beforeAll(async () => {
    result = await reconnectionTimeout("45s");
  });

  test("keeps the caller's value", () => {
    expect(result.status, result.stderr).toBe(0);
    expect(result.value).toBe("45s");
  });
});
