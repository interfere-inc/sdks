import { application } from "@interfere/test-utils/vitest/packed-application";
import { receiver } from "@interfere/test-utils/vitest/telemetry-receiver";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { cp } from "node:fs/promises";
import { join } from "node:path";
import { HttpResponse } from "msw";

export const configCases = [
  { bundler: "webpack", serverTracing: "full", platform: "vercel" },
  { bundler: "turbopack", serverTracing: "full", platform: null },
  { bundler: "webpack", serverTracing: "drain", platform: null },
  { bundler: "turbopack", serverTracing: "drain", platform: "vercel" },
] as const;

function environment(url: string, serverTracing: "full" | "drain") {
  return {
    INTERFERE_API_KEY: "interfere_secret_us_acceptance",
    INTERFERE_API_URL: url,
    INTERFERE_SOURCE_ID: "0123456789abcdef0123456789abcdef01234567",
    INTERFERE_ENVIRONMENT: "preview",
    OTEL_TRACES_SAMPLER: "always_on",
    OTEL_EXPORTER_OTLP_TRACES_ENDPOINT:
      serverTracing === "drain"
        ? `${url}/drain/v1/traces/platform`
        : `${url}/vendor/v1/traces`,
    OTEL_EXPORTER_OTLP_TRACES_PROTOCOL: "http/json",
  };
}

export async function prepareConfigFixtures() {
  const cleanup = new AsyncDisposableStack();

  try {
    const app = await application(`${import.meta.dirname}/..`, [
      "@interfere/next",
      "next",
      "react",
      "react-dom",
      "typescript",
      "@types/node",
      "@types/react",
      "@types/react-dom",
    ]);

    cleanup.defer(async () => app.close());

    const fixtures = [];

    for (const entry of configCases) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- Prepare builds serially to bound CPU and memory use.
      const collector = await receiver({
        sdkConfig: omitUndefined({
          platform: entry.platform ?? undefined,
          serverTracing:
            entry.serverTracing === "drain" ? entry.serverTracing : undefined,
        }),
        respond: (request) =>
          request.url === "/__fixture/requests"
            ? HttpResponse.json(
                collector.requests
                  .filter((item) => item.url !== "/__fixture/requests")
                  .map((item) => ({
                    method: item.method,
                    url: item.url,
                    body: item.body,
                    status: item.status,
                    headers: Object.fromEntries(item.headers),
                  })),
              )
            : undefined,
      });

      cleanup.defer(async () => collector.close());

      const root = join(app.root, `${entry.bundler}-${entry.serverTracing}`);

      // oxlint-disable-next-line eslint/no-await-in-loop -- Each variant owns its baked output under the shared installation.
      await cp(join(import.meta.dirname, "fixtures/acceptance"), root, {
        recursive: true,
      });

      const env = environment(collector.url, entry.serverTracing);

      // oxlint-disable-next-line eslint/no-await-in-loop -- Prepare builds serially to bound CPU and memory use.
      await app.buildNext(env, entry.bundler, root);

      // oxlint-disable-next-line eslint/no-await-in-loop -- Register teardown immediately after each server starts.
      const host = await app.start("serve.ts", env, root);

      cleanup.defer(async () => host.close());

      fixtures.push({
        ...entry,
        root,
        env,
        url: host.url,
        requestsUrl: `${collector.url}/__fixture/requests`,
      });
    }

    return { fixtures, close: async () => cleanup.disposeAsync() };
  } catch (error) {
    await cleanup.disposeAsync();

    throw error;
  }
}

declare module "vitest" {
  interface ProvidedContext {
    nextConfigFixtures: Awaited<
      ReturnType<typeof prepareConfigFixtures>
    >["fixtures"];
  }
}
