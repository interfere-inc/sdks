import type { ResolvedBuildConfig } from "../../config.js";
import { log } from "../logger.js";

export function resolveBrowserSourceMaps(
  config: ResolvedBuildConfig,
  productionBrowserSourceMaps: boolean | undefined,
) {
  const releasing = config.apiKey !== null && config.uploadSourceMaps;

  if (releasing && productionBrowserSourceMaps === false) {
    log.warn("Forcing productionBrowserSourceMaps", [
      "withInterfere() requires production source maps to symbolicate errors.",
      "Your `productionBrowserSourceMaps: false` was overridden to `true`.",
    ]);
  }

  return (releasing ? true : productionBrowserSourceMaps) satisfies
    | boolean
    | undefined;
}
