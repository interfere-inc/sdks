import {
  InterfereClient,
  InterfereError,
  InterfereTimeoutError,
} from "@interfere/javascript";
import { buildConfigSchema } from "@interfere/types/sdk/build-config";
import { remoteConfigInputSchema } from "@interfere/types/sdk/remote-config";
import { normalizeEnv, readProcessEnv } from "@interfere/types/sdk/runtime";

export interface BuildConfigCredential {
  readonly releaseToken: string;
}

export function buildConfigCredential(releaseToken: string | null | undefined) {
  return releaseToken
    ? ({ releaseToken } satisfies BuildConfigCredential)
    : null;
}

export type BuildConfigUnavailableReason = "http" | "network" | "timeout";

export interface BuildConfigRetry {
  readonly attempts?: number;
  readonly backoffMs?: number;
}

const DEFAULT_ATTEMPTS = 3;

const DEFAULT_BACKOFF_MS = 250;

const RETRYABLE_STATUSES = new Set([408, 425, 429]);

function unavailableConfig() {
  const onVercel = Boolean(normalizeEnv(readProcessEnv()?.["VERCEL"]));

  return buildConfigSchema.parse(
    onVercel
      ? { logSourcing: "drain", serverTracing: "drain" }
      : { logSourcing: "sdk", serverTracing: "full" },
  );
}

export function unavailableBuildConfig(failure: {
  readonly reason: BuildConfigUnavailableReason;
  readonly statusCode: number | undefined;
}) {
  return {
    reason: failure.reason,
    statusCode: failure.statusCode,
    config: unavailableConfig(),
    status: "unavailable" as const,
  };
}

// oxlint-disable-next-line anti-slop/no-unknown-parameters -- This is the catch boundary of a release or settings request and must classify any thrown value.
export function classifyRequestFailure(error: unknown) {
  const cause = error instanceof InterfereError ? error.cause : undefined;

  if (
    error instanceof InterfereTimeoutError ||
    cause === "timeout" ||
    (error instanceof Error &&
      (error.name === "AbortError" || error.name === "TimeoutError")) ||
    (cause instanceof Error &&
      (cause.name === "AbortError" || cause.name === "TimeoutError"))
  ) {
    return {
      reason: "timeout" as const,
      statusCode: undefined,
      retryable: true,
    };
  }

  if (error instanceof InterfereError && error.statusCode !== undefined) {
    return {
      reason: "http" as const,
      statusCode: error.statusCode,
      retryable:
        error.statusCode >= 500 || RETRYABLE_STATUSES.has(error.statusCode),
    };
  }

  return {
    reason: "network" as const,
    statusCode: undefined,
    retryable: true,
  };
}

export function buildConfigNotice(
  result: Awaited<ReturnType<typeof fetchBuildConfig>>,
) {
  if (result.status === "fetched") {
    return null;
  }

  if (result.status === "fallback") {
    return "Interfere returned SDK settings the build could not read. The build uses the default for each setting it could not read.";
  }

  const cause =
    result.statusCode === undefined
      ? result.reason
      : `${result.reason}, HTTP ${result.statusCode.toString()}`;

  const outcome =
    result.config.serverTracing === "drain"
      ? "The build turned off the SDK's own server trace and log export, so a platform drain cannot send them twice. Server-side SDK telemetry from this build stays off until the next build loads its settings."
      : "The build keeps the SDK's own server trace and log export on, as no platform drain was detected.";

  return `Could not load SDK settings from Interfere (${cause}). ${outcome}`;
}

export function createBuildConfigResolver(
  observe?: (result: Awaited<ReturnType<typeof fetchBuildConfig>>) => void,
  retry: BuildConfigRetry = {},
) {
  const pending = new Map<string, ReturnType<typeof fetchBuildConfig>>();

  return async (
    apiUrl: string,
    credential: BuildConfigCredential,
    buildScope = "",
    service?: {
      serviceName?: string | undefined;
      serviceNamespace?: string | undefined;
    },
  ) => {
    const key = JSON.stringify([
      buildScope,
      apiUrl,
      credential.releaseToken,
      service?.serviceName ?? "",
      service?.serviceNamespace ?? "",
    ]);

    let config = pending.get(key);

    if (!config) {
      config = fetchBuildConfig(apiUrl, credential, service, retry);

      pending.set(key, config);
    }

    const result = await config;

    observe?.(result);

    return result.config;
  };
}

async function readConfig(
  apiUrl: string,
  credential: BuildConfigCredential,
  service?: {
    serviceName?: string | undefined;
    serviceNamespace?: string | undefined;
  },
) {
  try {
    const client = new InterfereClient({
      baseUrl: apiUrl,
      releaseTokenHeader: { apiKey: credential.releaseToken },
      headers: {
        "x-interfere-service": service?.serviceName || undefined,
        "x-interfere-service-namespace": service?.serviceName
          ? service.serviceNamespace || undefined
          : undefined,
      },
      timeoutInSeconds: 3,
      maxRetries: 0,
    });

    return {
      response: await client.config.getSdkConfig(),
      failure: undefined,
    };
  } catch (error) {
    return { response: undefined, failure: classifyRequestFailure(error) };
  }
}

async function fetchBuildConfig(
  apiUrl: string,
  credential: BuildConfigCredential,
  service: {
    serviceName?: string | undefined;
    serviceNamespace?: string | undefined;
  } = {},
  retry: BuildConfigRetry = {},
) {
  const attempts = Math.max(1, retry.attempts ?? DEFAULT_ATTEMPTS);
  const backoffMs = retry.backoffMs ?? DEFAULT_BACKOFF_MS;

  let read = await readConfig(apiUrl, credential, service);

  /* oxlint-disable no-await-in-loop -- Each attempt waits for the previous failure and its backoff. */
  for (
    let attempt = 1;
    read.failure?.retryable && attempt < attempts;
    attempt += 1
  ) {
    await new Promise((resolve) => {
      setTimeout(resolve, backoffMs * 2 ** (attempt - 1));
    });

    read = await readConfig(apiUrl, credential, service);
  }

  /* oxlint-enable no-await-in-loop */

  if (read.failure) {
    return unavailableBuildConfig(read.failure);
  }

  const config = buildConfigSchema.parse(read.response);

  const resolved = { ...config, platform: config.platform ?? null };

  return remoteConfigInputSchema.safeParse(read.response).success
    ? { config: resolved, status: "fetched" as const }
    : { config: resolved, status: "fallback" as const };
}
