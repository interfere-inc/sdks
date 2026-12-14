import { BACKEND_HOSTS_GLOBAL } from "@interfere/types/sdk/remote-config/backend-hosts";
import { ANONYMOUS_REPLAY_GLOBAL } from "@interfere/types/sdk/remote-config/anonymous-replay";
import {
  buildConfigNotice,
  classifyRequestFailure,
  createBuildConfigResolver,
  unavailableBuildConfig,
} from "@interfere/build/config";
import {
  preflightReleaseBinding,
  resolveReleaseRequest,
} from "@interfere/build/release-request";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { InterfereClient } from "@interfere/javascript";
import type { Interfere } from "@interfere/javascript";
import {
  PHASE_DEVELOPMENT_SERVER,
  PHASE_PRODUCTION_BUILD,
} from "next/constants.js";
import { createReleaseResponse } from "@interfere/types/releases/definition";
import { localDevReleaseRequest } from "@interfere/types/releases/local-dev";
import { LOCAL_DEV_RELEASE_SLUG } from "@interfere/types/releases/slug";
import type { ReleaseSlug } from "@interfere/types/releases/slug";
import { isInterfereApiKey } from "@interfere/types/sdk/build-diagnostics";
import { INGEST_URL_GLOBAL } from "@interfere/types/sdk/injected-globals";
import { LOG_SOURCING_GLOBAL } from "@interfere/types/sdk/log-sourcing";
import { PLUGINS_GLOBAL } from "@interfere/types/sdk/remote-config/plugins";
import { PLATFORM_GLOBAL } from "@interfere/types/integrations/platforms/hosting";
import { SERVER_TRACING_GLOBAL } from "@interfere/types/sdk/server-tracing";
import type { ResolvedBuildConfig } from "../../config.js";
import type { NextConfig } from "next";
import { log } from "../logger.js";
import { PRODUCER_VERSION } from "../version.js";

/** The service configuration snapshot one production build resolves from `/v3/config`. */
export type ServiceConfig = Awaited<
  ReturnType<ReturnType<typeof createBuildConfigResolver>>
>;

interface BuildPreflight {
  readonly releaseConfig: ResolvedBuildConfig["releaseConfig"];
  readonly surfaceConfig: ServiceConfig | undefined;
  readonly registeredRelease: ResolvedBuildConfig["registeredRelease"];
  readonly releaseToken?: string | undefined;
  readonly releaseSlug?: ReleaseSlug;
}

export function preflightMode(phase: string, config: ResolvedBuildConfig) {
  if (phase === PHASE_PRODUCTION_BUILD) {
    return "build" satisfies PreflightMode;
  }

  return phase === PHASE_DEVELOPMENT_SERVER && config.apiKey
    ? ("development" satisfies PreflightMode)
    : null;
}

type PreflightMode = "build" | "development";

const LOCAL_DEV_MINT_BUDGET_MS = 5000;

const WITHOUT_PREFLIGHT: BuildPreflight = {
  releaseConfig: undefined,
  registeredRelease: undefined,
  surfaceConfig: undefined,
};

let fallbackLogged = false;

function warnSafeSettings(result: Parameters<typeof buildConfigNotice>[0]) {
  const notice = buildConfigNotice(result);

  if (!notice || fallbackLogged) {
    return;
  }

  fallbackLogged = true;

  log.warn("Using safe SDK settings", [notice]);
}

const resolveServiceConfig = createBuildConfigResolver(warnSafeSettings);

/** The server-bundle globals a service snapshot bakes, keyed like the loader renders them. */
export function serviceGlobals(config: ServiceConfig | undefined) {
  return omitUndefined({
    [SERVER_TRACING_GLOBAL]: config?.serverTracing,
    [LOG_SOURCING_GLOBAL]: config?.logSourcing,
    [PLATFORM_GLOBAL]: config?.platform,
    [INGEST_URL_GLOBAL]: config?.ingestUrl,
    [PLUGINS_GLOBAL]: config?.plugins,
    [BACKEND_HOSTS_GLOBAL]: config?.backendHosts,
    [ANONYMOUS_REPLAY_GLOBAL]: config?.anonymousReplayPolicy,
  });
}

function releaseClient(config: ResolvedBuildConfig) {
  if (
    !config.apiKey ||
    !isInterfereApiKey(config.apiKey) ||
    !config.buildId ||
    !config.releaseSlug
  ) {
    return null;
  }

  return new InterfereClient({
    baseUrl: config.apiUrl,
    apiKey: { token: config.apiKey },
    headers: {
      "x-interfere-producer-version": PRODUCER_VERSION,
      "x-interfere-service": config.serviceName,
    },
    maxRetries: 0,
    timeoutInSeconds: 10,
  });
}

async function registerRelease(
  client: InterfereClient,
  config: ResolvedBuildConfig,
  releaseConfig: Interfere.ReleasesConfigResponse | null,
) {
  if (!config.buildId || !config.releaseSlug) {
    return { registered: undefined, unavailable: undefined };
  }

  const request = resolveReleaseRequest({
    buildId: config.buildId,
    config: releaseConfig,
    environment: config.environment,
    producerVersion: PRODUCER_VERSION,
    releaseSlug: config.releaseSlug,
    service: config.serviceName ? { name: config.serviceName } : undefined,
  });

  try {
    return {
      registered: createReleaseResponse.parse(
        await client.releases.createRelease(request, {
          abortSignal: AbortSignal.timeout(60_000),
        }),
      ),
      unavailable: undefined,
    };
  } catch (error) {
    return {
      registered: undefined,
      unavailable: unavailableBuildConfig(classifyRequestFailure(error)),
    };
  }
}

function localDevelopmentClient(config: ResolvedBuildConfig) {
  if (!config.apiKey || !isInterfereApiKey(config.apiKey)) {
    return null;
  }

  return new InterfereClient({
    baseUrl: config.apiUrl,
    apiKey: { token: config.apiKey },
    headers: {
      "x-interfere-producer-version": PRODUCER_VERSION,
      "x-interfere-service": config.serviceName,
    },
    maxRetries: 0,
    timeoutInSeconds: 10,
  });
}

function warnLocalDevelopmentMint(reason: string) {
  log.warn("Could not mint a local development release token", [
    "The dev server sends no browser events.",
    reason,
  ]);
}

async function mintLocalDevelopmentRelease(config: ResolvedBuildConfig) {
  const client = localDevelopmentClient(config);

  if (!client) {
    warnLocalDevelopmentMint(
      "INTERFERE_API_KEY is not a valid Interfere API key.",
    );

    return WITHOUT_PREFLIGHT;
  }

  const registeredRelease = await client.releases
    .createRelease(
      localDevReleaseRequest({
        producerVersion: PRODUCER_VERSION,
        service: config.serviceName ? { name: config.serviceName } : undefined,
      }),
      { abortSignal: AbortSignal.timeout(LOCAL_DEV_MINT_BUDGET_MS) },
    )
    .then((response) => createReleaseResponse.parse(response))
    .catch(() => null);

  if (registeredRelease?.token) {
    return {
      ...WITHOUT_PREFLIGHT,
      registeredRelease,
      releaseToken: registeredRelease.token,
      releaseSlug: LOCAL_DEV_RELEASE_SLUG,
    } satisfies BuildPreflight;
  }

  warnLocalDevelopmentMint(
    "Check that Interfere is reachable, that INTERFERE_API_KEY has the release:write scope and that a service name resolves.",
  );

  return WITHOUT_PREFLIGHT;
}

async function preflightMintedRelease(
  config: ResolvedBuildConfig,
  releaseToken: string,
) {
  return {
    ...WITHOUT_PREFLIGHT,
    releaseToken,
    surfaceConfig: await resolveServiceConfig(
      config.apiUrl,
      { releaseToken },
      crypto.randomUUID(),
      { serviceName: config.serviceName },
    ),
  } satisfies BuildPreflight;
}

// oxlint-disable-next-line typescript/promise-function-async -- Ineligible builds do not start asynchronous preflight work.
function preflightBuild(config: ResolvedBuildConfig) {
  const client = releaseClient(config);

  if (!client) {
    return config.mintedReleaseToken
      ? preflightMintedRelease(config, config.mintedReleaseToken)
      : null;
  }

  return preflightReleaseBinding(client).then(async (releaseConfig) => {
    const { registered, unavailable } = await registerRelease(
      client,
      config,
      releaseConfig ?? null,
    );

    if (unavailable) {
      warnSafeSettings(unavailable);
    }

    return {
      releaseConfig: releaseConfig ?? undefined,
      registeredRelease: registered,
      releaseToken: registered?.token ?? undefined,
      surfaceConfig: registered?.token
        ? await resolveServiceConfig(
            config.apiUrl,
            { releaseToken: registered.token },
            crypto.randomUUID(),
            { serviceName: config.serviceName },
          )
        : unavailable?.config,
    } satisfies BuildPreflight;
  });
}

/**
 * Next evaluates the config more than once, through the same `withInterfere`
 * result. One preflight per resolved build config, or per credential for the
 * development mint, keeps that to one release registration and one set of
 * warnings.
 */
export function createBuildPreflight() {
  const preflights = new Map<string, Promise<BuildPreflight> | null>();

  const withBuildPreflight: (
    mode: PreflightMode | null,
    config: ResolvedBuildConfig,
    configured: (preflight: BuildPreflight) => NextConfig,
    // oxlint-disable-next-line typescript/promise-function-async -- Preserve synchronous configuration when no production preflight is needed.
  ) => NextConfig | Promise<NextConfig> = (mode, config, configured) => {
    const key =
      mode === "development"
        ? `development:${config.apiUrl}:${config.apiKey}:${config.serviceName}`
        : `${mode}:${JSON.stringify(config)}`;

    if (mode && !preflights.has(key)) {
      preflights.set(
        key,
        mode === "development"
          ? mintLocalDevelopmentRelease(config)
          : preflightBuild(config),
      );
    }

    const pending = mode ? (preflights.get(key) ?? null) : null;

    async function complete() {
      return configured((await pending) ?? WITHOUT_PREFLIGHT);
    }

    return pending ? complete() : configured(WITHOUT_PREFLIGHT);
  };

  return withBuildPreflight;
}
