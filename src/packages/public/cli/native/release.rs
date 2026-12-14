use std::future::Future;
use std::process::Stdio;
use std::time::Duration;

use clap::{Arg, ArgMatches, Command};
use fern_cli_sdk::error::CliError;
use fern_cli_sdk::openapi::AppContext;
use fern_cli_sdk::sdk_executor::SdkError;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde_json::{json, Map, Value};

pub const PRODUCER_VERSION: &str = concat!("@interfere/cli@", env!("CARGO_PKG_VERSION"));

const SECRET_PREFIXES: [&str; 3] = [
    "interfere_secret_us_",
    "interfere_secret_eu_",
    "interfere_ak_",
];
const SECRET_VARIABLES: [&str; 2] = ["INTERFERE_SECRET_KEY", "INTERFERE_API_KEY"];
const SLUG_PREFIX: &str = "rel_";
const SLUG_HEX_LEN: usize = 16;
const ENVIRONMENT_MAX_LENGTH: usize = 32;
const ENVIRONMENT_FALLBACKS: [&str; 3] = ["CLOUDFLARE_ENV", "VERCEL_TARGET_ENV", "VERCEL_ENV"];
const PROVIDERS: [&str; 3] = ["vercel", "cloudflare", "cli"];
const RETRY_BASE: Duration = Duration::from_secs(1);

pub fn release_args(command: Command) -> Command {
    command
        .arg(
            Arg::new("commit")
                .long("commit")
                .value_name("SHA")
                .required(true)
                .help("Full 40-character commit SHA the build was made from"),
        )
        .arg(
            Arg::new("service")
                .long("service")
                .value_name("NAME")
                .required(true)
                .help("Service name, the same one the build plugin and SDK use"),
        )
        .arg(
            Arg::new("environment")
                .long("environment")
                .value_name("NAME")
                .help(
                    "Deploy environment, such as production or preview; defaults to \
                     CLOUDFLARE_ENV, VERCEL_TARGET_ENV or VERCEL_ENV",
                ),
        )
}

pub fn mint_command() -> Command {
    release_args(
        Command::new("mint")
            .about("Register a commit's release and print its browser release token")
            .long_about(
                "Register the release for a commit and service exactly as the build plugins do, \
                 and print only its release token on stdout, so a trusted job can pass it to a \
                 build as INTERFERE_RELEASE_TOKEN. Reads the workspace secret from \
                 INTERFERE_SECRET_KEY or INTERFERE_API_KEY.",
            )
            .after_help(
                "Example:\n  \
                 token=$(interfere releases mint --commit \"$GITHUB_SHA\" --service checkout-web --environment production)",
            ),
    )
}

pub fn run_mint(matches: &ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    report(mint(matches, ctx))
}

fn mint(matches: &ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    let target = Target::from_matches(matches)?;
    if dry_run(matches) {
        return print_json(&json!({
            "dryRun": true,
            "method": "POST",
            "url": format!("{}/v3/releases", crate::api::request_base(ctx)?),
            "body": target.request(None, &read_env),
        }));
    }
    let client = Client::new(ctx, workspace_secret(&read_env)?, &target.service)?;
    let release = run_async(client.register(&target, 0))?;
    let token = release.token.ok_or_else(|| {
        CliError::Validation(format!(
            "Release {} has no token: the API did not attach the service to it.",
            release.slug
        ))
    })?;
    println!("{token}");
    Ok(())
}

pub fn report(result: Result<(), CliError>) -> Result<(), CliError> {
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(error.exit_code());
    }
    Ok(())
}

pub fn dry_run(matches: &ArgMatches) -> bool {
    matches
        .try_get_one::<bool>("dry-run")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false)
}

pub fn print_json(value: &Value) -> Result<(), CliError> {
    let text =
        serde_json::to_string_pretty(value).map_err(|error| CliError::Other(error.into()))?;
    println!("{text}");
    Ok(())
}

pub fn run_async<T>(future: impl Future<Output = Result<T, CliError>>) -> Result<T, CliError> {
    tokio::task::block_in_place(|| tokio::runtime::Handle::current().block_on(future))
}

pub fn read_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn env_value(env: &impl Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    env(name)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub fn is_workspace_secret(value: &str) -> bool {
    SECRET_PREFIXES
        .iter()
        .any(|prefix| value.starts_with(prefix))
}

pub fn workspace_secret(env: &impl Fn(&str) -> Option<String>) -> Result<String, CliError> {
    for name in SECRET_VARIABLES {
        let Some(value) = env_value(env, name) else {
            continue;
        };
        if is_workspace_secret(&value) {
            return Ok(value);
        }
        return Err(CliError::Auth(format!(
            "{name} is not a workspace secret: expected a key starting with {}. Release tokens and \
             public keys cannot register releases or publish source maps.",
            SECRET_PREFIXES.join(", ")
        )));
    }
    Err(CliError::Auth(
        "Set INTERFERE_SECRET_KEY or INTERFERE_API_KEY to a workspace secret with release:write."
            .into(),
    ))
}

pub fn parse_commit(raw: &str) -> Result<String, CliError> {
    let commit = raw.trim().to_ascii_lowercase();
    if commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Ok(commit);
    }
    Err(CliError::Validation(format!(
        "--commit takes a full 40-character hex commit SHA, got: {raw}"
    )))
}

pub fn derive_release_slug(commit: &str) -> String {
    let hex: String = commit
        .to_ascii_lowercase()
        .chars()
        .take(SLUG_HEX_LEN)
        .collect();
    format!("{SLUG_PREFIX}{hex}")
}

pub fn is_release_slug(slug: &str) -> bool {
    slug.strip_prefix(SLUG_PREFIX).is_some_and(|hex| {
        hex.len() == SLUG_HEX_LEN
            && hex
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    })
}

pub fn normalize_environment(
    explicit: Option<&str>,
    env: &impl Fn(&str) -> Option<String>,
) -> Result<Option<String>, CliError> {
    let normalize =
        |value: &str| Some(value.trim().to_lowercase()).filter(|value| !value.is_empty());
    let environment = explicit.and_then(normalize).or_else(|| {
        ENVIRONMENT_FALLBACKS
            .iter()
            .find_map(|name| env(name).as_deref().and_then(normalize))
    });
    match environment {
        Some(value) if value.chars().count() > ENVIRONMENT_MAX_LENGTH => Err(CliError::Validation(format!(
            "Deploy environment \"{value}\" is {} characters; the maximum is {ENVIRONMENT_MAX_LENGTH}.",
            value.chars().count()
        ))),
        other => Ok(other),
    }
}

pub fn destination_provider(
    configured: Option<&str>,
    env: &impl Fn(&str) -> Option<String>,
) -> &'static str {
    if let Some(provider) = configured.and_then(|value| PROVIDERS.into_iter().find(|p| *p == value))
    {
        return provider;
    }
    if env_value(env, "VERCEL").is_some() {
        return "vercel";
    }
    if env_value(env, "WORKERS_CI").is_some() || env_value(env, "CF_PAGES").is_some() {
        return "cloudflare";
    }
    "cli"
}

fn https_url(value: Option<String>) -> Value {
    match value {
        None => Value::Null,
        Some(url) if url.starts_with("https://") || url.starts_with("http://") => json!(url),
        Some(host) => json!(format!("https://{host}")),
    }
}

fn cloudflare_version_metadata(
    env: &impl Fn(&str) -> Option<String>,
) -> (Option<String>, Option<String>) {
    let Some(raw) = env_value(env, "CF_VERSION_METADATA") else {
        return (None, None);
    };
    let Ok(Value::Object(metadata)) = serde_json::from_str::<Value>(&raw) else {
        return (None, None);
    };
    let text = |key: &str| {
        metadata
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    (text("id"), text("tag"))
}

pub fn destination(provider: &str, slug: &str, env: &impl Fn(&str) -> Option<String>) -> Value {
    let read = |name: &str| env_value(env, name);
    match provider {
        "vercel" => {
            let environment = env("VERCEL_ENV")
                .or_else(|| env("VERCEL_TARGET_ENV"))
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            let deployment_id = read("VERCEL_DEPLOYMENT_ID");
            json!({
                "deploymentId": deployment_id,
                "deploymentUrl": https_url(read("VERCEL_URL")),
                "destinationReleaseId": deployment_id,
                "environment": environment,
                "environmentName": environment,
                "environmentTarget": environment,
                "provider": "vercel"
            })
        }
        "cloudflare" => {
            let (metadata_id, metadata_tag) = cloudflare_version_metadata(env);
            let version_id = read("CF_VERSION_ID")
                .or(metadata_id)
                .or_else(|| read("WORKERS_CI_BUILD_UUID"));
            let environment = read("WORKERS_CI_BRANCH").or(metadata_tag);
            json!({
                "accountId": read("CF_ACCOUNT_ID").or_else(|| read("CLOUDFLARE_ACCOUNT_ID")),
                "deploymentUrl": https_url(read("CF_PAGES_URL").or_else(|| read("WORKERS_CI_DEPLOY_URL"))),
                "destinationReleaseId": version_id,
                "environment": environment,
                "environmentName": environment,
                "environmentTarget": environment,
                "provider": "cloudflare",
                "scriptName": read("CF_WORKER_NAME").or_else(|| read("WORKERS_CI_SCRIPT_NAME")),
                "versionId": version_id
            })
        }
        _ => json!({
            "deploymentUrl": read("INTERFERE_DEPLOYMENT_URL"),
            "destinationReleaseId": slug,
            "environment": null,
            "provider": "cli"
        }),
    }
}

pub fn apply_environment(destination: &mut Value, environment: Option<&str>) {
    let (Some(environment), Some(fields)) = (environment, destination.as_object_mut()) else {
        return;
    };
    fields.insert("environment".into(), json!(environment));
    if fields.get("provider").and_then(Value::as_str) != Some("cli") {
        fields.insert("environmentName".into(), json!(environment));
        fields.insert("environmentTarget".into(), json!(environment));
    }
}

fn git(args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git")
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|value| !value.is_empty())
}

fn repository(env: &impl Fn(&str) -> Option<String>) -> Option<String> {
    let candidate = env_value(env, "GITHUB_REPOSITORY").or_else(|| {
        match (
            env_value(env, "VERCEL_GIT_REPO_OWNER"),
            env_value(env, "VERCEL_GIT_REPO_SLUG"),
        ) {
            (Some(owner), Some(slug)) => Some(format!("{owner}/{slug}")),
            _ => None,
        }
    })?;
    let mut parts = candidate.split('/');
    let valid = matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(owner), Some(name), None)
            if !owner.is_empty() && !name.is_empty() && !candidate.chars().any(char::is_whitespace)
    );
    valid.then_some(candidate)
}

pub fn source(commit: &str, env: &impl Fn(&str) -> Option<String>) -> Value {
    let mut source = Map::new();
    if let Some(login) = env_value(env, "VERCEL_GIT_COMMIT_AUTHOR_LOGIN") {
        source.insert("authorLogin".into(), json!(login));
    }
    let branch = env_value(env, "VERCEL_GIT_COMMIT_REF")
        .or_else(|| env_value(env, "GITHUB_REF_NAME"))
        .or_else(|| env_value(env, "GITHUB_HEAD_REF"))
        .or_else(|| git(&["rev-parse", "--abbrev-ref", "HEAD"]))
        .unwrap_or_else(|| "unknown".into());
    let message = env_value(env, "VERCEL_GIT_COMMIT_MESSAGE")
        .or_else(|| git(&["log", "-1", "--pretty=%B", commit]))
        .unwrap_or_default();
    source.insert("branch".into(), json!(branch));
    source.insert("commitMessage".into(), json!(message));
    source.insert("commitSha".into(), json!(commit));
    source.insert("provider".into(), json!("github"));
    if let Some(repository) = repository(env) {
        source.insert("repository".into(), json!(repository));
    }
    Value::Object(source)
}

pub struct Target {
    pub commit: String,
    pub service: String,
    pub environment: Option<String>,
}

impl Target {
    pub fn from_matches(matches: &ArgMatches) -> Result<Self, CliError> {
        let text = |id: &str| matches.get_one::<String>(id).map(String::as_str);
        let commit = parse_commit(text("commit").unwrap_or_default())?;
        let service = text("service")
            .map(str::trim)
            .filter(|service| !service.is_empty())
            .ok_or_else(|| {
                CliError::Validation("--service takes a non-empty service name.".into())
            })?
            .to_string();
        let environment = normalize_environment(text("environment"), &read_env)?;
        Ok(Self {
            commit,
            service,
            environment,
        })
    }

    pub fn slug(&self) -> String {
        derive_release_slug(&self.commit)
    }

    pub fn request(
        &self,
        configured: Option<&str>,
        env: &impl Fn(&str) -> Option<String>,
    ) -> Value {
        let slug = self.slug();
        let mut destination = destination(destination_provider(configured, env), &slug, env);
        apply_environment(&mut destination, self.environment.as_deref());
        json!({
            "buildId": self.commit,
            "destination": destination,
            "producerVersion": PRODUCER_VERSION,
            "service": { "name": self.service },
            "slug": slug,
            "source": source(&self.commit, env),
        })
    }
}

pub struct Release {
    pub slug: String,
    pub token: Option<String>,
}

pub struct Client {
    http: reqwest::Client,
    base: String,
    secret: String,
    service: String,
}

impl Client {
    pub fn new(ctx: &AppContext, secret: String, service: &str) -> Result<Self, CliError> {
        Ok(Self {
            http: ctx.http_config().build_client()?,
            base: crate::api::request_base(ctx)?,
            secret,
            service: service.to_string(),
        })
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&self.secret)
            .header(ACCEPT, "application/json")
            .header("x-interfere-service", &self.service)
            .header("x-interfere-producer-version", PRODUCER_VERSION)
    }

    pub async fn send(&self, request: RequestBuilder, retries: u32) -> Result<Response, CliError> {
        let mut attempt = 0;
        loop {
            let pending = request.try_clone().ok_or_else(|| {
                CliError::Other(std::io::Error::other("request body cannot be retried").into())
            })?;
            match pending.send().await {
                Ok(response) if response.status().is_success() => return Ok(response),
                Ok(response) if attempt < retries && retryable(response.status()) => {}
                Ok(response) => {
                    let status = response.status().as_u16();
                    let body = response.text().await.unwrap_or_default();
                    return Err(SdkError::Http { status, body }.into_cli_error());
                }
                Err(error) if attempt < retries && (error.is_timeout() || error.is_connect()) => {}
                Err(error) => return Err(SdkError::from(error).into_cli_error()),
            }
            tokio::time::sleep(RETRY_BASE * 2u32.pow(attempt)).await;
            attempt += 1;
        }
    }

    pub async fn json(&self, request: RequestBuilder, retries: u32) -> Result<Value, CliError> {
        let response = self.send(request, retries).await?;
        let bytes = response
            .bytes()
            .await
            .map_err(|error| SdkError::from(error).into_cli_error())?;
        serde_json::from_slice(&bytes).map_err(|error| {
            CliError::Validation(format!("The API answered with invalid JSON: {error}"))
        })
    }

    async fn configured_provider(&self) -> Option<String> {
        let request = self
            .request(Method::GET, "/v3/releases/config")
            .timeout(Duration::from_secs(10));
        let config = self.json(request, 0).await.ok()?;
        let text = |value: &Value| value.as_str().map(str::to_string);
        let nullable_text = |value: &Value| value.is_null() || value.is_string();
        let org = config.get("org")?;
        let surface = config.get("surface")?;
        let bound = org.get("id").is_some_and(Value::is_string)
            && org
                .get("slug")
                .and_then(Value::as_str)
                .is_some_and(|slug| !slug.is_empty())
            && surface.get("id").is_some_and(Value::is_string)
            && surface
                .get("slug")
                .and_then(Value::as_str)
                .is_some_and(|slug| !slug.is_empty())
            && surface.get("sourceProvider").is_some_and(nullable_text)
            && surface
                .get("destinationProvider")
                .is_some_and(nullable_text);
        if !bound {
            return None;
        }
        surface.get("destinationProvider").and_then(text)
    }

    pub async fn register(&self, target: &Target, retries: u32) -> Result<Release, CliError> {
        let configured = self.configured_provider().await;
        let body = target.request(configured.as_deref(), &read_env);
        let request = self
            .request(Method::POST, "/v3/releases")
            .header(CONTENT_TYPE, "application/json")
            .timeout(Duration::from_secs(60))
            .body(body.to_string());
        let response = self.json(request, retries).await?;
        let slug = response["destination"]["slug"]
            .as_str()
            .filter(|slug| is_release_slug(slug))
            .ok_or_else(|| {
                CliError::Validation(format!(
                    "The API registered the release without a valid slug: {}",
                    response["destination"]
                ))
            })?
            .to_string();
        let token = response["token"]
            .as_str()
            .filter(|token| !token.is_empty())
            .map(str::to_string);
        Ok(Release { slug, token })
    }
}

fn retryable(status: StatusCode) -> bool {
    status == StatusCode::REQUEST_TIMEOUT
        || status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

#[cfg(test)]
#[path = "release_test.rs"]
mod tests;
