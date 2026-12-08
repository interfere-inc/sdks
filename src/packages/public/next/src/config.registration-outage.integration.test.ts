import { releaseSourceIdEnvKeys } from "@interfere/types/integrations";

import { writeFileSync } from "node:fs";
import path from "node:path";
import type { NextConfig } from "next";
import { PHASE_PRODUCTION_BUILD } from "next/constants";

import { HttpResponse, http } from "msw";
import { releaseNetwork, withTempProject } from "../test/fixtures/build.js";
import { withInterfere } from "./config.js";
import { log } from "./internal/logger.js";
import {
  afterEach,
  assert,
  beforeEach,
  describe,
  expect,
  test,
  vi,
} from "vitest";

beforeEach(() => {
  releaseNetwork.use(
    http.get("*/v3/releases/config", () => HttpResponse.error()),
    http.get("*/v3/config", () => HttpResponse.json({})),
  );

  vi.stubEnv("OTEL_SERVICE_NAME", undefined);

  vi.stubEnv("VERCEL_ENV", undefined);

  vi.stubEnv("VERCEL_TARGET_ENV", undefined);

  vi.stubEnv("CLOUDFLARE_ENV", undefined);

  vi.stubEnv("INTERFERE_ENVIRONMENT", undefined);
});

afterEach(() => {
  vi.restoreAllMocks();

  vi.unstubAllEnvs();
});

function stubProductionBuild(projectDir: string) {
  vi.stubEnv("INTERFERE_API_KEY", "interfere_ak_test_xxx");

  vi.stubEnv("INTERFERE_API_URL", "https://in.example.com");

  for (const key of releaseSourceIdEnvKeys) {
    vi.stubEnv(key, undefined);
  }

  vi.stubEnv(
    "VERCEL_GIT_COMMIT_SHA",
    "abc0123456789def0123456789abcdef01234567",
  );

  process.chdir(projectDir);

  writeFileSync(path.join(projectDir, "instrumentation-client.ts"), "");

  writeFileSync(path.join(projectDir, "instrumentation.ts"), "export {};\n");
}

function serializedGlobals(output: NextConfig) {
  const rule = output.turbopack?.rules?.["**/instrumentation.ts"];

  if (!rule || Array.isArray(rule)) {
    throw new Error("Expected a Turbopack instrumentation rule");
  }

  const loader = rule.loaders?.[0];

  assert.exists(loader, "Expected a configured instrumentation loader");

  // oxlint-disable-next-line anti-slop/no-runtime-typeof
  if (typeof loader === "string") {
    throw new TypeError("Expected a configured instrumentation loader");
  }

  const serializedValues = loader.options?.["serializedValues"];

  // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Turbopack options accept JSON values; the generated serialized values must specifically be strings.
  if (typeof serializedValues !== "string") {
    throw new TypeError("Expected serialized instrumentation loader options");
  }

  return serializedValues;
}

describe("a build whose release registration fails", () => {
  test("on Vercel bakes the modes that cannot double-send and warns once with the reason", async () => {
    expect.assertions(4);

    await withTempProject("next-registration-outage-", async (projectDir) => {
      stubProductionBuild(projectDir);

      vi.stubEnv("VERCEL", "1");

      const warn = vi.spyOn(log, "warn");

      releaseNetwork.use(
        http.post("*/v3/releases", () =>
          HttpResponse.json({}, { status: 503 }),
        ),
      );

      const output = await withInterfere()(PHASE_PRODUCTION_BUILD);

      expect(JSON.parse(serializedGlobals(output))).toMatchObject({
        __INTERFERE_LOG_SOURCING__: "drain",
        __INTERFERE_SERVER_TRACING__: "drain",
      });

      expect(JSON.parse(serializedGlobals(output))).not.toHaveProperty(
        "__INTERFERE_PLATFORM__",
      );

      expect(warn).toHaveBeenCalledTimes(1);

      expect(warn).toHaveBeenCalledWith("Using safe SDK settings", [
        expect.stringContaining("(http, HTTP 503)"),
      ]);
    });
  });

  test("off Vercel keeps the SDK's own export on and never fails the build", async () => {
    expect.assertions(2);

    await withTempProject("next-registration-outage-", async (projectDir) => {
      stubProductionBuild(projectDir);

      vi.stubEnv("VERCEL", undefined);

      releaseNetwork.use(
        http.post("*/v3/releases", () => HttpResponse.error()),
      );

      const output = await withInterfere()(PHASE_PRODUCTION_BUILD);

      expect(JSON.parse(serializedGlobals(output))).toMatchObject({
        __INTERFERE_LOG_SOURCING__: "sdk",
        __INTERFERE_SERVER_TRACING__: "full",
      });

      expect(JSON.parse(serializedGlobals(output))).not.toHaveProperty(
        "__INTERFERE_PLATFORM__",
      );
    });
  });

  test("that the API rejects bakes the same safe modes and does not fail the build", async () => {
    expect.assertions(1);

    await withTempProject("next-registration-outage-", async (projectDir) => {
      stubProductionBuild(projectDir);

      vi.stubEnv("VERCEL", "1");

      releaseNetwork.use(
        http.post("*/v3/releases", () =>
          HttpResponse.json({}, { status: 401 }),
        ),
      );

      const output = await withInterfere()(PHASE_PRODUCTION_BUILD);

      expect(JSON.parse(serializedGlobals(output))).toMatchObject({
        __INTERFERE_LOG_SOURCING__: "drain",
        __INTERFERE_SERVER_TRACING__: "drain",
      });
    });
  });
});
