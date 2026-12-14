# Interfere GitHub Actions

Build without a workspace secret: one job holds `INTERFERE_API_KEY` and mints the release, the build bakes the browser-safe release token, and the same trusted job uploads the source maps afterwards. Server telemetry still reads `INTERFERE_API_KEY` from the server's runtime environment.

Pin each action to a full commit SHA of this repository.

```yaml
jobs:
  release:
    runs-on: ubuntu-latest
    outputs:
      release-token: ${{ steps.mint.outputs.release-token }}
    steps:
      - id: mint
        uses: interfere-inc/sdks/actions/mint-release@<commit-sha>
        with:
          api-key: ${{ secrets.INTERFERE_API_KEY }}
          service: storefront

  build:
    needs: release
    runs-on: your-build-runner
    env:
      INTERFERE_RELEASE_TOKEN: ${{ needs.release.outputs.release-token }}
      INTERFERE_SOURCE_ID: ${{ github.sha }}
    steps:
      - run: next build

  source-maps:
    needs: build
    runs-on: ubuntu-latest
    steps:
      - uses: interfere-inc/sdks/actions/upload-sourcemaps@<commit-sha>
        with:
          api-key: ${{ secrets.INTERFERE_API_KEY }}
          service: storefront
          directories: |
            build/.next/static
            build/.next/server
```

The build must keep its maps for the upload (`productionBrowserSourceMaps: true`, `experimental.serverSourceMaps: true` and `withInterfere({ sourceMaps: { purge: false } }, nextConfig)`), and must not serve them.

| Action              | Inputs                                                                                                | Output          |
| ------------------- | ----------------------------------------------------------------------------------------------------- | --------------- |
| `mint-release`      | `api-key`, `service`, `commit` (default `github.sha`), `environment`, `cli-version`                   | `release-token` |
| `upload-sourcemaps` | `api-key`, `service`, `directories` (one per line), `commit`, `environment`, `bundler`, `cli-version` |                 |
