# Interfere CLI

Command-line access to the Interfere API for developers and coding agents.

```sh
npm install -g @interfere/cli
interfere auth login --scheme oauth-production
export INTERFERE_WORKSPACE=your-workspace
interfere problems list
```

The CLI opens your browser for sign-in and organization selection. Authentication uses PKCE and stores credentials in your operating system's credential store. Linux static builds use a file restricted to your user. Expired access tokens refresh automatically.

## Sign in without a browser

```sh
interfere login --device
```

Device sign-in prints a one-time code and a URL. Open the URL from any browser, enter the code, and the CLI finishes signing in on its own. `interfere login` and `interfere auth login` choose device sign-in automatically over SSH, in CI, or on Linux without a display; pass `--no-browser` to print the URL instead of opening it. Device sign-in stores the same credential as browser sign-in, so every later command works the same way. Device sign-in must be enabled on the Interfere OAuth application; until it is, the CLI says so and points back to browser sign-in or `INTERFERE_ACCESS_TOKEN`.

## Discover commands

```sh
interfere --help
interfere problems --help
interfere problems get --schema
interfere problems get --args.problem-id PROBLEM_ID
interfere audit list
interfere keys private --help
interfere billing invoices list
interfere users invitations list
interfere notifications settings --help
interfere scim --help
interfere support --help
```

API commands come from the published API contract and support `--help`, `--schema`, and `--dry-run`. Use `--schema` to discover arguments before constructing a request. Dry runs show the request without sending it; the API still performs final validation when you execute it.

The command tree follows product workflows. Internal entitlements, subscriptions, presence, fingerprint rollups, and replay chunks are excluded from public discovery.

## Inspect a problem

```sh
interfere problems inspect PROBLEM_ID --workspace your-workspace
interfere problems inspect PROBLEM_ID --query '{problem: problem, findings: findings}' --format json
interfere problems inspect PROBLEM_ID --dry-run
```

`problems inspect` combines problem details, its timeline, and related findings. It exits with an error if either request fails. Its dry run lists the planned requests without contacting the API. This composite command supports `--help`; use `problems get --schema` and `findings list-by-problem --schema` for the underlying API schemas.

## Call any API path

`interfere api` sends a request to any Interfere API path with the same sign-in, keys and profiles as the other commands. `{workspace}` in the path becomes the workspace from `--workspace`, `INTERFERE_WORKSPACE` or the active profile.

```sh
interfere api GET /v3/workspaces
interfere api POST /v3/workspaces/{workspace}/queries/problems.getById -f 'args[problemId]=PROBLEM_ID'
interfere api GET /v3/findings/FINDING_ID/traces -F limit=50 --paginate --query 'traces[*].traceId'
```

- `-f key=value` adds a string field and `-F key=value` a typed one: `true`, `false`, `null` and integers become JSON values, and `@file` reads the value from a file. Brackets nest fields (`args[problemId]`) and `[]` appends to an array.
- Fields become a JSON body, or query parameters for `GET` and `HEAD` and when `--input FILE` (or `--input -` for standard input) supplies the body.
- `-H 'Name: value'` adds a header, and `--include` prints the status line and response headers before the body.
- `--paginate` requests each following page while the response returns a `cursor`, and prints every page; `--query` applies to each page.
- `--dry-run` prints the request without sending it or your credentials. The path must start with `/`; use `--base-url` to change the host.

## Output for scripts and agents

Piped output defaults to JSON. Use `--format json` to request JSON explicitly, or `--query` to select fields with JMESPath. Errors in machine output modes are JSON on stdout with a nonzero exit status. Check the exit status before using the output as a successful response.

```sh
interfere problems list --format json
interfere problems get --args.problem-id PROBLEM_ID --dry-run
```

## Update company context

```sh
interfere companies update-context --end-user-org-id COMPANY_ID \
  --json '{"tier":"Enterprise"}'
interfere companies get-context --end-user-org-id COMPANY_ID
interfere companies update-contexts \
  --json '{"companies":[{"endUserOrgId":"COMPANY_ID","tier":"Enterprise"}]}'
```

Use `--json` to set the tier; `"tier":null` clears it. Tier names are trimmed, case-sensitive and unique within the workspace; assigning a new name creates that tier with the gray shade. Manage tier names and shades with the tiers endpoints (`GET|POST /v3/workspaces/{slug}/tiers`, `PATCH|DELETE /v3/workspaces/{slug}/tiers/{value}`). Bulk updates accept up to 100 distinct existing companies and either all succeed or all fail.

Company IDs come from `interfere companies list`. Reading and updating company context require the corresponding workspace permissions.

## Credentials and workspaces

`INTERFERE_ACCESS_TOKEN` supplies a user access token for noninteractive runs. Build API operations use a workspace secret. API commands read it from `INTERFERE_SECRET_KEY`; the SDK build plugins read the same kind of credential from `INTERFERE_API_KEY`, and `interfere releases mint` and `interfere sourcemaps upload` read either, preferring `INTERFERE_SECRET_KEY`. Each credential applies only to API operations that accept it. Never put workspace secrets in browser code.

Set `INTERFERE_WORKSPACE` or pass `--workspace` for workspace operations. Named profiles can store workspace defaults and credentials. Use `interfere profiles --help` for profile commands. Explicit flags override profile values, and profile values override environment variables.

## Services and workspace keys

Use `interfere services --help` to discover service reads and settings commands. `services.setType` records an explicit type that telemetry inference cannot overwrite. `services.setWebsiteSettings` replaces the service's website settings without requiring an App or changing workspace defaults. Read the service first and preserve settings you are not changing; use the generated command's `--schema` to inspect the complete settings object. MCP exposes the same operations under the `services` group.

Interfere organizes telemetry by service. `serviceName`, with an optional `serviceNamespace`, names the service, and every request carries it: SDK requests send `x-interfere-service` and `x-interfere-service-namespace`, and OTLP requests use the `service.name` and `service.namespace` resource attributes. Interfere records a service the first time it sees one, within the workspace's service limit.

Build plugins use a workspace secret with `release:write` and a service name to register releases and bake release tokens into browser bundles. Servers and collectors use a workspace secret with `org:telemetry:write`. Source-map publication is automatic in the framework plugins; outside them, [`interfere releases mint` and `interfere sourcemaps upload`](#releases-and-source-maps-from-ci) do the same work.

Keep the service name aligned between the build plugin, browser initialization and server registration. This is telemetry identity, separate from the CLI's `--workspace` selection.

### Plain OpenTelemetry in the browser

A website can send traces and logs with the stock OpenTelemetry browser exporters and no Interfere SDK. The credential is a release token, never a workspace secret: a secret in a page is public, and the gateway does not allow `Authorization` or `x-api-key` in browser requests.

Mint the token at build time with a workspace secret that has `release:write`. [`interfere releases mint`](#releases-and-source-maps-from-ci) registers the release for the commit and service and prints only the token:

```sh
INTERFERE_RELEASE_TOKEN=$(interfere releases mint --commit "$GITHUB_SHA" --service checkout-web --environment production)
```

The command sends `POST /v3/releases` with the `x-interfere-service` header, and the response's `token` is the value to ship. A release registered without that header has no service and its `token` is `null`.

Build the token into the bundle, then point the OTLP/HTTP JSON exporter at the drain with it:

```ts
import { OTLPTraceExporter } from "@opentelemetry/exporter-trace-otlp-http";

const exporter = new OTLPTraceExporter({
  url: "https://api.interfere.com/drain/v1/traces",
  headers: { "x-interfere-release-token": INTERFERE_RELEASE_TOKEN },
});
```

Logs go to `/drain/v1/logs` and metrics to `/drain/v1/metrics` with the same header. Set `headers` on every exporter: a transport that uses `sendBeacon` cannot carry a custom header, so its exports are refused.

- The token names the workspace, service and release. Interfere overwrites `service.name`, `service.namespace` and `interfere.release.slug` on every export with the token's values, so the resource attributes in the page do not choose the service.
- The gateway answers the browser's CORS preflight for any origin and allows the `Content-Type` and `x-interfere-release-token` headers an OTLP exporter needs. It does not allow `Authorization` or `x-api-key`. A refused export still carries the CORS headers, so the page can read the problem.
- A trace span must carry its `traceId` and `spanId`; the drain answers `400` to an export with a span that has neither. An OpenTelemetry exporter always sets both.
- Revoking a release or pausing its service stops that token's data: a revoked release answers `401`, a paused service is acknowledged and dropped.

Without the SDK there are no Interfere sessions (the exporter sends no `x-interfere-session`, `x-interfere-window` or `x-interfere-device`), no session replay and no identified users. Spans and logs land under the service, tied to the release.

### Legacy credentials

`--public-key` and `INTERFERE_PUBLIC_KEY` are deprecated legacy inputs for older API operations. They remain documented for compatibility, not for new SDK setup. Per-App keys are deprecated; migrate builds to workspace secrets and release tokens.

Use `interfere keys public --help` to inspect the legacy key-management commands.

### Environment variables

| Variable                 | Description                                                                                      |
| ------------------------ | ------------------------------------------------------------------------------------------------ |
| `INTERFERE_PUBLIC_KEY`   | Deprecated legacy public key for older API operations; not used in new SDK setup.                |
| `INTERFERE_SECRET_KEY`   | CLI credential source for a workspace build secret; SDKs use INTERFERE_API_KEY instead.          |
| `INTERFERE_API_KEY`      | Workspace secret for `releases mint` and `sourcemaps upload` when INTERFERE_SECRET_KEY is unset. |
| `INTERFERE_ACCESS_TOKEN` | User access token for noninteractive API commands.                                               |
| `INTERFERE_WORKSPACE`    | Default workspace for workspace operations.                                                      |

## Releases and source maps from CI

Two commands do what the framework build plugins do at build time, for a trusted job that holds the workspace secret:

```sh
interfere releases mint --commit SHA --service NAME [--environment ENV]
interfere sourcemaps upload --commit SHA --service NAME [--environment ENV] [--bundler NAME] DIR...
```

- `releases mint` registers the release for a full 40-character commit SHA and a service, and prints only its release token on stdout, so `token=$(interfere releases mint ...)` works. Diagnostics go to stderr. It exits nonzero when the credential is missing or not a workspace secret, when the API refuses the registration, or when the release has no token. The release slug is `rel_` plus the first 16 hex characters of the commit, the same slug a build plugin bakes for that commit outside Vercel, and registering it again is an idempotent update.
- `sourcemaps upload` finds every `.js`, `.mjs` and `.cjs` file with a sibling `.map` file under each folder, registers the commit's release, and publishes the maps to it. Upload paths are relative to each folder's parent, so `.next/static` uploads as `static/chunks/...`; Interfere matches them to the `_next/static/chunks/...` URLs in stack traces. A chunk's `//# debugId=` comment, else the map's `debugId`, identifies each map. The command never writes or deletes files, and it exits nonzero when no pairs are found or the API refuses any step. `--bundler` (`webpack` by default; also `turbopack`, `rollup`, `rolldown` or `tsc`) records which bundler built the maps.
- Both commands read the workspace secret from `INTERFERE_SECRET_KEY`, then `INTERFERE_API_KEY`, and refuse a release token or public key before sending anything. The secret needs `release:write`. `--environment` defaults to `CLOUDFLARE_ENV`, `VERCEL_TARGET_ENV` or `VERCEL_ENV`; `INTERFERE_ENVIRONMENT` still selects the CLI's API environment, not the deploy environment. `--dry-run` prints the release request or the files it would upload without sending anything.

### Builds without a workspace secret

Keep the workspace secret out of the build entirely: a trusted job mints the token before the build and uploads the maps after it.

1. The trusted job runs `interfere releases mint --commit "$SHA" --service checkout-web --environment production` and passes the output to the build as `INTERFERE_RELEASE_TOKEN`, with `INTERFERE_SOURCE_ID` set to the same commit. A release token is safe to bake into the browser bundle. `@interfere/next` reads it in place of minting one, so the build needs no secret. The build bakes the same release slug only outside Vercel: a Vercel build adds its deployment ID to the slug.
2. The build keeps its source maps: set `productionBrowserSourceMaps: true` and `experimental.serverSourceMaps: true` in `next.config`, and wrap it with `withInterfere({ sourceMaps: { purge: false } }, nextConfig)` so the plugin leaves the maps on disk. Export the build's `.next/static` and `.next/server` folders to the trusted job, then delete every `.map` file from the deployable output. Source maps must not ship to production.
3. The trusted job runs `interfere sourcemaps upload --commit "$SHA" --service checkout-web --environment production .next/static .next/server` on the exported folders.

Use the same commit, service and environment in both steps.

## Preview environment

```sh
export INTERFERE_ENVIRONMENT=preview
interfere auth login --scheme oauth-preview
interfere problems list --workspace your-preview-workspace
```

The default environment is `production`. Preview uses a separate OAuth client, API endpoint, and stored credential. Use separate profiles for workspaces in different environments.

## Supported systems

Native binaries are available for macOS on Apple Silicon and Intel, Linux on ARM64 and x64, and Windows on x64. npm selects the platform package through optional dependencies, so keep optional dependencies enabled. Installation does not run a download script.
