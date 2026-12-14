import { omitUndefined } from "@interfere/helpers/omit-undefined";
import type { Interfere, InterfereClient } from "@interfere/javascript";
import { completeSourceMapsResponse } from "@interfere/types/data/source-maps";
import { extractRichness } from "@interfere/types/sdk/source-map-richness";

import { uploadSourceMapChunks } from "./upload/chunks.ts";

const MILLIS_PER_SECOND = 1000;

/** Signs, uploads and finalizes one release's source maps, returning the uploaded byte count; throws unless the server accepts the complete batch. */
export async function publishSourceMaps(options: {
  client: InterfereClient;
  releaseSlug: string;
  environment: string | undefined;
  bundler: Interfere.ManifestBundler;
  sourceFileCount: number;
  files: readonly (Interfere.CompleteSourceMapFile & { content: string })[];
}) {
  const { client, environment, files, releaseSlug } = options;

  const signed = await client.releases.signSourceMapUploads(
    {
      releaseSlug,
      environment,
      files: files.map((file) => ({
        path: file.path,
        sizeBytes: new TextEncoder().encode(file.content).byteLength,
        sha256: file.hash,
        ...extractRichness(file.content),
      })),
    },
    { abortSignal: AbortSignal.timeout(60_000) },
  );

  const totalBytes = await uploadSourceMapChunks({
    compression: "gzip",
    client,
    environment,
    releaseSlug,
    files,
    signed,
  });

  const accepted = completeSourceMapsResponse.safeParse(
    await client.releases.finalizeSourceMaps(
      {
        releaseSlug,
        environment,
        bundler: options.bundler,
        sourceFileCount: options.sourceFileCount,
        files: files.map(({ path, hash, debugId, chunkUrl, chunkUrls }) =>
          omitUndefined({ path, hash, debugId, chunkUrl, chunkUrls }),
        ),
      },
      {
        abortSignal: AbortSignal.timeout(
          Math.max(0, signed.expiresAt * MILLIS_PER_SECOND - Date.now()),
        ),
      },
    ),
  );

  if (
    !accepted.success ||
    !accepted.data.ok ||
    accepted.data.fileCount !== files.length
  ) {
    throw new Error("Source-map server did not accept the complete batch");
  }

  return totalBytes;
}
