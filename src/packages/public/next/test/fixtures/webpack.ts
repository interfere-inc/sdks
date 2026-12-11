import { PHASE_DEVELOPMENT_SERVER } from "next/constants";
import loadConfig from "next/dist/server/config";
import type { WebpackConfigContext } from "next/dist/server/config-shared";
import webpack, { Compiler } from "webpack";
import type { Configuration } from "webpack";

export function webpackCompiler(configuration: Configuration) {
  const options = webpack.config.getNormalizedWebpackOptions(configuration);

  webpack.config.applyWebpackOptionsDefaults(options);

  const compiler = new Compiler(options.context ?? process.cwd(), options);

  for (const plugin of options.plugins) {
    // oxlint-disable-next-line anti-slop/no-runtime-typeof -- Webpack accepts both function plugins and objects with apply().
    if (typeof plugin === "function") {
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- Webpack's normalized plugin type includes Function; function plugins receive the compiler as both this and their argument.
      const apply = plugin as (this: Compiler, compiler: Compiler) => void;

      apply.call(compiler, compiler);
    } else {
      plugin.apply(compiler);
    }
  }

  return compiler;
}

export async function webpackContext(projectDir: string) {
  const config = await loadConfig(PHASE_DEVELOPMENT_SERVER, projectDir, {
    customConfig: {},
    silent: true,
  });

  return {
    dir: projectDir,
    dev: true,
    isServer: false,
    buildId: "test-build",
    config,
    defaultLoaders: { babel: { loader: "next/dist/build/babel/loader/index" } },
    totalPages: 1,
    webpack,
  } satisfies WebpackConfigContext;
}
