import type { CreateReleaseResponse } from "@interfere/types/releases/definition";
import { cleanupSourceMaps } from "@interfere/build/cleanup-source-maps";
import { sourceMapUploadFetch } from "@interfere/build/source-map-upload-fetch";
import { InterfereClient } from "@interfere/javascript";
import type { Interfere } from "@interfere/javascript";
import type { ReleaseSlug } from "@interfere/types/releases/slug";
import { diagnoseRelease } from "@interfere/types/sdk/build-diagnostics";
import type { ReleaseDiagnostic } from "@interfere/types/sdk/build-diagnostics";

import { existsSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import type { Logger } from "vite";

import { PRODUCER_VERSION } from "../../version";
import type { createBuildReceipt } from "./build-receipt";
import { runReleasePipeline } from "./pipeline";
import { DIAGNOSTIC_CONTEXT } from "./preflight";
import {
  RELEASE_CLIENT_RETRY,
  RELEASE_REQUEST_BUDGET_MS,
} from "./request-budget";
import { discoverByPairing, pairSourceMapsForCleanup } from "./source-maps";
import type { DiscoveryResult } from "./source-maps";

function logDiagnostic(logger: Logger, diagnostic: ReleaseDiagnostic) {
  for (const line of [diagnostic.title, ...diagnostic.details]) {
    logger[diagnostic.severity](`[interfere] ${line}`);
  }
}

export interface PluginState {
  releaseConfig?: Interfere.ReleasesConfigResponse | undefined;
  receipt?: ReturnType<typeof createBuildReceipt> | undefined;
  apiHost: string | undefined;
  apiKey: string | undefined;
  apiUrl: string;
  buildStartedAt: number;
  commitSha: string | null;
  releaseEnabled: boolean;
  retainSourceMaps: boolean;
  skippedRelease: { title: string; details: readonly string[] } | null;
  uploadSourceMaps: boolean;
  environment: string | null;
  isProductionBuild: boolean;
  libraryBuild: boolean;
  logger: Logger;
  projectDir: string;
  releaseToken?: boolean;
  registeredRelease?: CreateReleaseResponse | undefined;
  serviceName: string | undefined;
  releaseSlug: ReleaseSlug | null;
  serverBuild: boolean;
  ssrBuild: boolean;
  serverSourcemapsDir: string;
  uploadOutDir: string;
  releaseStarted: boolean;
  uploadComplete: boolean;
  clientOutDirs: readonly string[];
  environmentOutDirs: readonly string[];
  watch: boolean;
}

type UploadReadyPluginState = PluginState & {
  apiKey: string;
  commitSha: string;
  releaseSlug: ReleaseSlug;
};

// WARNING: buildStartedAt is floored to the second and a file's mtime comes from the kernel's coarse clock, which trails Date.now() by up to one tick, so a map written in the build's first milliseconds can be stamped before the floored second; the slack keeps it fresh (interfere-tvw.17.354).
const MTIME_CLOCK_SLACK_MS = 1000;

function hasFreshServerSourceMaps(root: string, sinceMs: number) {
  if (!existsSync(root)) {
    return false;
  }

  const entries = readdirSync(root, { withFileTypes: true });

  for (const entry of entries) {
    const absolute = path.join(root, entry.name);

    if (entry.isDirectory()) {
      if (hasFreshServerSourceMaps(absolute, sinceMs)) {
        return true;
      }

      continue;
    }

    if (!entry.name.endsWith(".map")) {
      continue;
    }

    if (statSync(absolute).mtimeMs >= sinceMs - MTIME_CLOCK_SLACK_MS) {
      return true;
    }
  }

  return false;
}

export function isReleaseReady(
  state: PluginState,
): state is UploadReadyPluginState {
  return Boolean(
    state.releaseEnabled &&
    state.apiKey &&
    state.releaseSlug &&
    state.commitSha &&
    !state.releaseStarted,
  );
}

function shouldWaitForServerOutput(state: UploadReadyPluginState) {
  return (
    state.uploadSourceMaps &&
    state.serverBuild &&
    !state.ssrBuild &&
    !hasFreshServerSourceMaps(state.serverSourcemapsDir, state.buildStartedAt)
  );
}

type ReleasePipelineResult = Awaited<ReturnType<typeof runReleasePipeline>>;

function logCleanupFailures(
  logger: Logger,
  failures: ReleasePipelineResult["cleanupFailures"],
) {
  for (const failure of failures) {
    logger.warn(
      `[interfere] cleanup left ${failure.absolute} on disk: ${failure.code ?? failure.message}`,
    );
  }
}

function nestedOutDirs(state: PluginState, outDir: string) {
  return state.environmentOutDirs.filter((other) => {
    const rel = path.relative(outDir, other);

    return rel !== "" && !rel.startsWith("..") && !path.isAbsolute(rel);
  });
}

function discoveryRoots(state: PluginState) {
  if (state.environmentOutDirs.length > 0) {
    return state.environmentOutDirs.map((outDir) => ({
      distDir: outDir,
      excludeDirs: nestedOutDirs(state, outDir),
      publicPathRewrites: [],
    }));
  }

  return [
    {
      distDir: state.uploadOutDir,
      excludeDirs: [],
      publicPathRewrites: [
        ...state.clientOutDirs.flatMap((outDir) => {
          const from = path
            .relative(state.uploadOutDir, outDir)
            .replaceAll("\\", "/");

          return from === "" || from.startsWith("..") || path.isAbsolute(from)
            ? []
            : [{ from, to: "" }];
        }),
        { from: "public", to: "" },
      ],
    },
  ];
}

async function pairAllSourceMapsForCleanup(state: PluginState) {
  const pairs = await Promise.all(
    discoveryRoots(state).map(async (root) =>
      pairSourceMapsForCleanup(root.distDir, root.excludeDirs),
    ),
  );

  return pairs.flat();
}

async function discoverEveryRoot(state: UploadReadyPluginState) {
  const settled = await Promise.allSettled(
    discoveryRoots(state).map(async (root) =>
      discoverByPairing({
        ...root,
        projectDir: state.projectDir,
        subtrees: ["."],
      }),
    ),
  );

  const failure = settled.find((result) => result.status === "rejected");

  if (failure) {
    throw failure.reason;
  }

  const results = settled.flatMap((result) =>
    result.status === "fulfilled" ? [result.value] : [],
  );

  return {
    files: results.flatMap((result) => result.files),
    missingSourceMapCount: results.reduce(
      (sum, result) => sum + result.missingSourceMapCount,
      0,
    ),
    sourceFileCount: results.reduce(
      (sum, result) => sum + result.sourceFileCount,
      0,
    ),
  } satisfies DiscoveryResult;
}

async function discoverUploadableSourceMaps(state: UploadReadyPluginState) {
  let discovered: DiscoveryResult;

  try {
    discovered = await discoverEveryRoot(state);
  } catch (error) {
    logDiagnostic(state.logger, diagnoseRelease(DIAGNOSTIC_CONTEXT, error));

    return null;
  }

  if (discovered.missingSourceMapCount > 0) {
    state.logger.warn(
      `[interfere] ${discovered.missingSourceMapCount} referenced source map(s) not found. Errors in those chunks will not resolve to source.`,
    );
  }

  if (discovered.files.length === 0) {
    state.logger.warn(
      "[interfere] No source maps found; the release remains unready. Enable source-map generation and upload them during the build.",
    );

    return null;
  }

  return discovered;
}

async function publishRelease(
  state: UploadReadyPluginState,
  discovered: DiscoveryResult,
) {
  const { apiKey, apiUrl, releaseSlug, commitSha, logger } = state;

  const client = new InterfereClient({
    fetch: sourceMapUploadFetch,
    baseUrl: apiUrl,
    apiKey: { token: apiKey },
    headers: {
      "user-agent": PRODUCER_VERSION,
      "x-interfere-service": state.serviceName,
    },
    ...RELEASE_CLIENT_RETRY,
  });

  const releasesConfig =
    state.releaseConfig ??
    (await client.releases.getReleasesConfig({
      abortSignal: AbortSignal.timeout(RELEASE_REQUEST_BUDGET_MS),
    }));

  const result = await runReleasePipeline({
    client,
    buildId: commitSha,
    bundler: "rollup",
    discovery: discovered,
    environment: state.environment,
    producerVersion: PRODUCER_VERSION,
    releaseSlug,
    releasesConfig,
    service: state.serviceName ? { name: state.serviceName } : undefined,
    registeredRelease: state.registeredRelease,
    capturePublication: state.receipt !== undefined,
    uploadSourceMaps: state.uploadSourceMaps,
  });

  logCleanupFailures(logger, result.cleanupFailures);

  if (result.publication) {
    state.receipt?.recordPublication(result.publication);
  }

  if (!result.timing) {
    logger.info(
      `[interfere] release ${result.releaseSlug} registered without source maps.`,
    );

    return;
  }

  logger.info(
    `[interfere] source-map stages (ms): create=${result.timing.createRelease}, sign=${result.timing.sign}, session=${result.timing.session}, upload=${result.timing.upload}, finalize=${result.timing.finalize}, receipt=${result.timing.receipt}, cleanup=${result.timing.cleanup}; bytes=${result.timing.totalBytes}.`,
  );

  state.uploadComplete = true;

  logger.info(
    `[interfere] release ${result.releaseSlug} confirmed — ${result.fileCount} maps, ${result.timing.total}ms.`,
  );
}

export async function releaseBuild(state: UploadReadyPluginState) {
  const { logger, releaseSlug } = state;

  logger.info(
    state.uploadSourceMaps
      ? `[interfere] uploading source maps for release ${releaseSlug}…`
      : `[interfere] registering release ${releaseSlug} without source maps…`,
  );

  const discovered = state.uploadSourceMaps
    ? await discoverUploadableSourceMaps(state)
    : { files: [], missingSourceMapCount: 0, sourceFileCount: 0 };

  if (!discovered) {
    logCleanupFailures(
      logger,
      await cleanupSourceMaps(await pairAllSourceMapsForCleanup(state)),
    );

    return;
  }

  try {
    await publishRelease(state, discovered);
  } catch (error) {
    logDiagnostic(logger, diagnoseRelease(DIAGNOSTIC_CONTEXT, error));
  }

  if (!state.uploadComplete) {
    logCleanupFailures(logger, await cleanupSourceMaps(discovered.files));
  }
}

export async function releaseBuildWhenReady(state: PluginState) {
  if (!isReleaseReady(state)) {
    return;
  }

  if (shouldWaitForServerOutput(state)) {
    state.logger.info(
      `[interfere] waiting for server build output in ${path.relative(state.projectDir, state.serverSourcemapsDir)} before uploading source maps.`,
    );

    return;
  }

  state.releaseStarted = true;

  await releaseBuild(state);
}
