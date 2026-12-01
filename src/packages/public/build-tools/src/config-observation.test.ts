import { HttpResponse, http } from "msw";
import { setupServer } from "msw/node";
import { afterAll, afterEach, beforeAll, expect, test, vi } from "vitest";
import { buildConfigNotice, createBuildConfigResolver } from "./config";

const server = setupServer();

beforeAll(() => server.listen({ onUnhandledFrame: "error" }));

afterEach(() => {
  server.resetHandlers();

  vi.unstubAllEnvs();
});

afterAll(() => server.close());

test("records a malformed config as fallback", async () => {
  server.use(
    http.get("https://config.test/v3/config", () =>
      HttpResponse.json({ plugins: { errors: "invalid" } }),
    ),
  );

  const observe =
    vi.fn<NonNullable<Parameters<typeof createBuildConfigResolver>[0]>>();

  await createBuildConfigResolver(observe)("https://config.test", {
    releaseToken: "public-key",
  });

  expect(observe).toHaveBeenCalledWith({
    config: { platform: null, plugins: undefined },
    status: "fallback",
  });
});

test.each([
  {
    respond: () => HttpResponse.json({}, { status: 503 }),
    reason: "http",
    statusCode: 503,
    notice: "(http, HTTP 503)",
  },
  {
    respond: () => HttpResponse.error(),
    reason: "network",
    statusCode: undefined,
    notice: "(network)",
  },
])(
  "records the drain modes and names the reason on Vercel: $reason",
  async ({ respond, reason, statusCode, notice }) => {
    vi.stubEnv("VERCEL", "1");

    server.use(http.get("https://config.test/v3/config", respond));

    const observed: Parameters<typeof buildConfigNotice>[0][] = [];

    await createBuildConfigResolver(
      (result) => {
        observed.push(result);
      },
      { backoffMs: 0 },
    )("https://config.test", { releaseToken: "public-key" });

    expect(observed).toStrictEqual([
      {
        config: { logSourcing: "drain", serverTracing: "drain" },
        reason,
        statusCode,
        status: "unavailable",
      },
    ]);

    expect(observed.map((result) => buildConfigNotice(result))).toStrictEqual([
      expect.stringContaining(notice),
    ]);

    expect(observed.map((result) => buildConfigNotice(result))).toStrictEqual([
      expect.stringContaining("turned off"),
    ]);
  },
);

test("records full SDK telemetry and says so off Vercel", async () => {
  vi.stubEnv("VERCEL", undefined);

  server.use(
    http.get("https://config.test/v3/config", () =>
      HttpResponse.json({}, { status: 503 }),
    ),
  );

  const observed: Parameters<typeof buildConfigNotice>[0][] = [];

  await createBuildConfigResolver(
    (result) => {
      observed.push(result);
    },
    { backoffMs: 0 },
  )("https://config.test", { releaseToken: "public-key" });

  expect(observed).toStrictEqual([
    {
      config: { logSourcing: "sdk", serverTracing: "full" },
      reason: "http",
      statusCode: 503,
      status: "unavailable",
    },
  ]);

  expect(observed.map((result) => buildConfigNotice(result))).toStrictEqual([
    expect.stringContaining("keeps the SDK"),
  ]);
});

test("raises no notice for a fetched config", () => {
  expect(
    buildConfigNotice({ config: { platform: null }, status: "fetched" }),
  ).toBeNull();
});
