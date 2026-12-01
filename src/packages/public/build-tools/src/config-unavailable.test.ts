import { setupServer } from "msw/node";
import { HttpResponse, delay, http } from "msw";

import { InterfereError } from "@interfere/javascript";
import { resolveServerTracing } from "@interfere/types/sdk/server-tracing";

import {
  buildConfigNotice,
  classifyRequestFailure,
  createBuildConfigResolver,
  unavailableBuildConfig,
} from "./config";
import {
  afterAll,
  afterEach,
  beforeAll,
  describe,
  expect,
  test,
  vi,
} from "vitest";

const server = setupServer();

const url = "https://config.test";

const DRAIN = { logSourcing: "drain", serverTracing: "drain" } as const;

const FULL = { logSourcing: "sdk", serverTracing: "full" } as const;

const NO_BACKOFF = { backoffMs: 0 };

beforeAll(() => {
  server.listen({ onUnhandledFrame: "error" });
});

afterEach(() => {
  server.resetHandlers();

  vi.unstubAllEnvs();
});

afterAll(() => {
  server.close();
});

describe("when the API cannot answer", () => {
  test.each([
    { respond: () => HttpResponse.json({}, { status: 503 }) },
    { respond: () => HttpResponse.error() },
  ])(
    "a build on Vercel resolves to drain with the platform left to the runtime",
    async ({ respond }) => {
      vi.stubEnv("VERCEL", "1");

      server.use(http.get("https://config.test/v3/config", respond));

      const config = await createBuildConfigResolver(undefined, NO_BACKOFF)(
        url,
        { releaseToken: "first" },
      );

      expect(config).toStrictEqual(DRAIN);

      expect(
        resolveServerTracing({
          env: { VERCEL: "1" },
          injected: config.serverTracing,
          platform: config.platform,
        }),
      ).toStrictEqual({ mode: "drain", vercel: true });
    },
  );

  test.each([
    { respond: () => HttpResponse.json({}, { status: 503 }) },
    { respond: () => HttpResponse.error() },
  ])(
    "a build off Vercel resolves to full SDK telemetry",
    async ({ respond }) => {
      vi.stubEnv("VERCEL", undefined);

      server.use(http.get("https://config.test/v3/config", respond));

      await expect(
        createBuildConfigResolver(undefined, NO_BACKOFF)(url, {
          releaseToken: "first",
        }),
      ).resolves.toStrictEqual(FULL);
    },
  );

  test("a transient failure is retried and the next answer is used", async () => {
    vi.stubEnv("VERCEL", "1");

    const answers = [
      HttpResponse.json({}, { status: 503 }),
      HttpResponse.json({ serverTracing: "full" }),
    ];

    let calls = 0;

    server.use(
      http.get("https://config.test/v3/config", () => {
        calls += 1;

        return answers.shift();
      }),
    );

    const observe =
      vi.fn<NonNullable<Parameters<typeof createBuildConfigResolver>[0]>>();

    await expect(
      createBuildConfigResolver(observe)(url, { releaseToken: "first" }),
    ).resolves.toStrictEqual({ platform: null, serverTracing: "full" });

    expect(calls).toBe(2);

    expect(observe).toHaveBeenCalledExactlyOnceWith({
      config: { platform: null, serverTracing: "full" },
      status: "fetched",
    });
  });

  test("gives up after three attempts", async () => {
    vi.stubEnv("VERCEL", "1");

    let calls = 0;

    server.use(
      http.get("https://config.test/v3/config", () => {
        calls += 1;

        return HttpResponse.json({}, { status: 503 });
      }),
    );

    await expect(
      createBuildConfigResolver(undefined, NO_BACKOFF)(url, {
        releaseToken: "first",
      }),
    ).resolves.toStrictEqual(DRAIN);

    expect(calls).toBe(3);
  });

  test("does not retry a request the API rejected", async () => {
    vi.stubEnv("VERCEL", "1");

    let calls = 0;

    server.use(
      http.get("https://config.test/v3/config", () => {
        calls += 1;

        return HttpResponse.json({}, { status: 401 });
      }),
    );

    const observe =
      vi.fn<NonNullable<Parameters<typeof createBuildConfigResolver>[0]>>();

    await expect(
      createBuildConfigResolver(observe, NO_BACKOFF)(url, {
        releaseToken: "first",
      }),
    ).resolves.toStrictEqual(DRAIN);

    expect(calls).toBe(1);

    expect(observe).toHaveBeenCalledExactlyOnceWith({
      config: DRAIN,
      reason: "http",
      statusCode: 401,
      status: "unavailable",
    });
  });

  test("names a read that outlasts the 3 s budget as a timeout", async () => {
    vi.stubEnv("VERCEL", "1");

    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

    try {
      server.use(
        http.get("https://config.test/v3/config", async () => {
          await delay("infinite");

          return HttpResponse.json({});
        }),
      );

      const observe =
        vi.fn<NonNullable<Parameters<typeof createBuildConfigResolver>[0]>>();

      const resolution = createBuildConfigResolver(observe, {
        attempts: 1,
        backoffMs: 0,
      })(url, { releaseToken: "first" });

      await vi.advanceTimersByTimeAsync(3000);

      await expect(resolution).resolves.toStrictEqual(DRAIN);

      expect(observe).toHaveBeenCalledWith({
        config: DRAIN,
        reason: "timeout",
        statusCode: undefined,
        status: "unavailable",
      });
    } finally {
      vi.useRealTimers();
    }
  });

  test("gives every caller sharing one unavailable read the same modes", async () => {
    vi.stubEnv("VERCEL", "1");

    let calls = 0;

    server.use(
      http.get("https://config.test/v3/config", () => {
        calls += 1;

        return HttpResponse.error();
      }),
    );

    const resolve = createBuildConfigResolver(undefined, NO_BACKOFF);

    await expect(
      Promise.all([
        resolve(url, { releaseToken: "first" }),
        resolve(url, { releaseToken: "first" }),
      ]),
    ).resolves.toStrictEqual([DRAIN, DRAIN]);

    expect(calls).toBe(3);
  });
});

describe("when the release registration cannot answer", () => {
  test("classifies a rejected request by its status and a dropped one as network", () => {
    expect(
      classifyRequestFailure(
        new InterfereError({ message: "unavailable", statusCode: 503 }),
      ),
    ).toStrictEqual({ reason: "http", retryable: true, statusCode: 503 });

    expect(
      classifyRequestFailure(
        new InterfereError({ message: "unauthorized", statusCode: 401 }),
      ),
    ).toStrictEqual({ reason: "http", retryable: false, statusCode: 401 });

    expect(classifyRequestFailure(new TypeError("fetch failed"))).toStrictEqual(
      { reason: "network", retryable: true, statusCode: undefined },
    );

    expect(
      classifyRequestFailure(new DOMException("aborted", "TimeoutError")),
    ).toStrictEqual({
      reason: "timeout",
      retryable: true,
      statusCode: undefined,
    });
  });

  test("a build on Vercel resolves to drain and names the reason", () => {
    vi.stubEnv("VERCEL", "1");

    const result = unavailableBuildConfig({
      reason: "http",
      statusCode: 503,
    });

    expect(result).toStrictEqual({
      config: DRAIN,
      reason: "http",
      statusCode: 503,
      status: "unavailable",
    });

    expect(buildConfigNotice(result)).toContain("(http, HTTP 503)");
  });

  test("a build off Vercel resolves to full SDK telemetry", () => {
    vi.stubEnv("VERCEL", undefined);

    expect(
      unavailableBuildConfig({ reason: "timeout", statusCode: undefined })
        .config,
    ).toStrictEqual(FULL);
  });
});
