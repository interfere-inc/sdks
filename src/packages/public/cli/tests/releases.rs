use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{json, Value};
use wiremock::{
    matchers::{body_partial_json, header, method, path, query_param},
    Mock, MockServer, Request, ResponseTemplate,
};

const COMMIT: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b";
const SLUG: &str = "rel_9f86d081884c7d65";
const SECRET: &str = "interfere_secret_us_cli_test";
const PROVIDER_VARIABLES: [&str; 14] = [
    "VERCEL",
    "VERCEL_ENV",
    "VERCEL_TARGET_ENV",
    "VERCEL_URL",
    "VERCEL_DEPLOYMENT_ID",
    "VERCEL_GIT_COMMIT_REF",
    "VERCEL_GIT_COMMIT_MESSAGE",
    "VERCEL_GIT_COMMIT_AUTHOR_LOGIN",
    "VERCEL_GIT_REPO_OWNER",
    "VERCEL_GIT_REPO_SLUG",
    "WORKERS_CI",
    "CF_PAGES",
    "CLOUDFLARE_ENV",
    "GITHUB_REPOSITORY",
];

fn cli(args: &[&str], credentials: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_interfere"));
    for (name, _) in std::env::vars().filter(|(name, _)| name.starts_with("INTERFERE_")) {
        command.env_remove(name);
    }
    for name in PROVIDER_VARIABLES {
        command.env_remove(name);
    }
    command
        .args(args)
        .env("INTERFERE_ENVIRONMENT", "production")
        .env("GITHUB_REF_NAME", "main");
    for (name, value) in credentials {
        command.env(name, value);
    }
    command.output().unwrap()
}

fn succeeded(output: &Output) {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn failed(output: &Output) {
    assert!(
        !output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.is_empty(),
        "stdout must stay empty on failure: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

async fn mount_config(server: &MockServer, destination_provider: Value) {
    Mock::given(method("GET"))
        .and(path("/v3/releases/config"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "org": { "id": "00000000-0000-0000-0000-000000000001", "slug": "acme" },
            "surface": {
                "id": "00000000-0000-0000-0000-000000000002",
                "slug": "checkout-web",
                "environmentFiltering": false,
                "sourceProvider": "github",
                "destinationProvider": destination_provider,
                "sdkConfig": null
            },
            "service": null
        })))
        .mount(server)
        .await;
}

fn release_response(token: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "build": { "hash": COMMIT },
        "destination": { "id": "d1", "slug": SLUG, "environment": "production" },
        "org": { "id": "o1", "slug": "acme" },
        "source": { "id": "s1" },
        "service": { "id": "svc1", "name": "checkout-web", "namespace": null },
        "surface": null,
        "token": token
    }))
}

async fn mount_release(server: &MockServer, token: Value) {
    Mock::given(method("POST"))
        .and(path("/v3/releases"))
        .respond_with(release_response(token))
        .mount(server)
        .await;
}

fn mint_args<'a>(server: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "releases",
        "mint",
        "--commit",
        COMMIT,
        "--service",
        "checkout-web",
        "--base-url",
        server,
    ];
    args.extend_from_slice(extra);
    args
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mint_registers_the_release_like_the_build_plugins_and_prints_only_the_token() {
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    Mock::given(method("POST"))
        .and(path("/v3/releases"))
        .and(header("Authorization", format!("Bearer {SECRET}").as_str()))
        .and(header("x-interfere-service", "checkout-web"))
        .and(header(
            "x-interfere-producer-version",
            concat!("@interfere/cli@", env!("CARGO_PKG_VERSION")),
        ))
        .and(body_partial_json(json!({
            "buildId": COMMIT,
            "slug": SLUG,
            "producerVersion": concat!("@interfere/cli@", env!("CARGO_PKG_VERSION")),
            "service": { "name": "checkout-web" },
            "destination": {
                "provider": "cli",
                "destinationReleaseId": SLUG,
                "deploymentUrl": null,
                "environment": "production"
            },
            "source": { "provider": "github", "commitSha": COMMIT, "branch": "main" }
        })))
        .respond_with(release_response(json!("release-token-1")))
        .expect(1)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &mint_args(&uri, &["--environment", "Production"]),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    succeeded(&output);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "release-token-1\n"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mint_accepts_the_sdk_api_key_variable() {
    let server = MockServer::start().await;
    mount_config(&server, json!(null)).await;
    Mock::given(method("POST"))
        .and(path("/v3/releases"))
        .and(header(
            "Authorization",
            "Bearer interfere_ak_from_sdk_variable",
        ))
        .and(body_partial_json(json!({
            "destination": { "provider": "cli", "environment": null }
        })))
        .respond_with(release_response(json!("release-token-2")))
        .expect(1)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &mint_args(&uri, &[]),
        &[("INTERFERE_API_KEY", "interfere_ak_from_sdk_variable")],
    );
    succeeded(&output);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "release-token-2\n"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mint_uses_the_configured_destination_provider() {
    let server = MockServer::start().await;
    mount_config(&server, json!("vercel")).await;
    Mock::given(method("POST"))
        .and(path("/v3/releases"))
        .and(body_partial_json(json!({
            "destination": {
                "provider": "vercel",
                "deploymentId": null,
                "environment": "preview",
                "environmentName": "preview",
                "environmentTarget": "preview"
            }
        })))
        .respond_with(release_response(json!("release-token-3")))
        .expect(1)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &mint_args(&uri, &["--environment", "preview"]),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    succeeded(&output);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mint_refuses_non_secret_credentials_before_sending_anything() {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let uri = server.uri();
    for credential in [
        ("INTERFERE_API_KEY", "interfere_pk_us_public"),
        ("INTERFERE_SECRET_KEY", "eyJhbGciOiJFZERTQSJ9.release.token"),
    ] {
        let output = cli(&mint_args(&uri, &[]), &[credential]);
        failed(&output);
        assert!(
            stderr(&output).contains(credential.0),
            "{}",
            stderr(&output)
        );
    }
    let output = cli(&mint_args(&uri, &[]), &[]);
    failed(&output);
    assert!(
        stderr(&output).contains("INTERFERE_API_KEY"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mint_fails_when_the_release_has_no_token() {
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    mount_release(&server, json!(null)).await;
    let uri = server.uri();
    let output = cli(&mint_args(&uri, &[]), &[("INTERFERE_SECRET_KEY", SECRET)]);
    failed(&output);
    assert!(stderr(&output).contains("token"), "{}", stderr(&output));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mint_fails_when_registration_is_refused() {
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    Mock::given(method("POST"))
        .and(path("/v3/releases"))
        .respond_with(
            ResponseTemplate::new(403).set_body_json(json!({ "message": "Missing release:write" })),
        )
        .expect(1)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(&mint_args(&uri, &[]), &[("INTERFERE_SECRET_KEY", SECRET)]);
    failed(&output);
    assert!(
        stderr(&output).contains("release:write"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn mint_rejects_a_commit_that_is_not_a_full_sha() {
    let output = cli(
        &[
            "releases",
            "mint",
            "--commit",
            "9f86d08",
            "--service",
            "checkout-web",
            "--base-url",
            "http://127.0.0.1:9",
        ],
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    failed(&output);
    assert!(stderr(&output).contains("40"), "{}", stderr(&output));
}

#[test]
fn release_commands_are_discoverable() {
    let output = Command::new(env!("CARGO_BIN_EXE_interfere"))
        .args(["releases", "--help"])
        .output()
        .unwrap();
    succeeded(&output);
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("mint"), "{help}");
    assert!(help.contains("create-release"), "{help}");

    let output = Command::new(env!("CARGO_BIN_EXE_interfere"))
        .args(["sourcemaps", "upload", "--help"])
        .output()
        .unwrap();
    succeeded(&output);
    let help = String::from_utf8(output.stdout).unwrap();
    for flag in ["--commit", "--service", "--environment", "--bundler"] {
        assert!(help.contains(flag), "missing {flag}: {help}");
    }
}

struct Build(PathBuf);

impl Build {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "interfere-cli-sourcemaps-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, relative: &str, content: &str) -> &Self {
        let file = self.0.join(relative);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
        self
    }

    fn dir(&self, relative: &str) -> String {
        self.0.join(relative).to_string_lossy().into_owned()
    }

    fn files(&self) -> Vec<PathBuf> {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    out.push(path);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.0, &mut out);
        out.sort();
        out
    }
}

impl Drop for Build {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const APP_MAP: &str = r#"{"version":3,"file":"app.js","sources":["a.ts"],"sourcesContent":["x"],"names":["x"],"mappings":"AAAA"}"#;
const SERVER_MAP: &str = r#"{"version":3,"sources":["b.ts"],"names":[],"mappings":"AAAA","debugId":"aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"}"#;

fn next_build() -> Build {
    let build = Build::new();
    build
        .write(
            ".next/static/chunks/app.js",
            "console.log(1);\n//# sourceMappingURL=app.js.map\n",
        )
        .write(".next/static/chunks/app.js.map", APP_MAP)
        .write(".next/static/chunks/no-map.js", "console.log(2);\n")
        .write(
            ".next/server/chunks/page.mjs",
            "export {};\n//# debugId=11111111-2222-4333-8444-555555555555\n",
        )
        .write(".next/server/chunks/page.mjs.map", SERVER_MAP)
        .write(".next/server/chunks/data.json.map", "{}");
    build
}

fn decoded_body(request: &Request) -> Value {
    let gzip = request
        .headers
        .get("content-encoding")
        .is_some_and(|value| value == "gzip");
    let bytes = if gzip {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(request.body.as_slice())
            .read_to_end(&mut out)
            .unwrap();
        out
    } else {
        request.body.clone()
    };
    serde_json::from_slice(&bytes).unwrap()
}

fn session(batch: Value, present: &[&str], paths: &[&str]) -> ResponseTemplate {
    let expires_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 600;
    let mut body = json!({
        "expiresAt": expires_at,
        "uploadGrant": "grant-1",
        "uploads": paths
            .iter()
            .map(|path| json!({ "path": path, "present": present.contains(path) }))
            .collect::<Vec<_>>()
    });
    if !batch.is_null() {
        body["batchUpload"] = batch;
    }
    ResponseTemplate::new(200).set_body_json(body)
}

fn upload_args<'a>(server: &'a str, dirs: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "sourcemaps",
        "upload",
        "--commit",
        COMMIT,
        "--service",
        "checkout-web",
        "--environment",
        "production",
        "--base-url",
        server,
    ];
    args.extend_from_slice(dirs);
    args
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sourcemaps_upload_publishes_sibling_maps_to_the_commit_release() {
    let build = next_build();
    let before: Vec<(PathBuf, Vec<u8>)> = build
        .files()
        .into_iter()
        .map(|file| {
            let bytes = std::fs::read(&file).unwrap();
            (file, bytes)
        })
        .collect();
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    Mock::given(method("POST"))
        .and(path("/v3/releases"))
        .and(header("Authorization", format!("Bearer {SECRET}").as_str()))
        .and(body_partial_json(
            json!({ "buildId": COMMIT, "slug": SLUG }),
        ))
        .respond_with(release_response(json!("release-token")))
        .expect(1)
        .mount(&server)
        .await;
    let paths = ["server/chunks/page.mjs.map", "static/chunks/app.js.map"];
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/sign")))
        .and(query_param("environment", "production"))
        .and(header("x-interfere-source-map-compression", "gzip"))
        .respond_with(session(
            json!({ "version": 1, "compression": "gzip", "maxBodyBytes": 524288, "maxFiles": 32 }),
            &["server/chunks/page.mjs.map"],
            &paths,
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/batch")))
        .and(query_param("environment", "production"))
        .and(header("x-interfere-upload-grant", "grant-1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "fileCount": 1 })),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/finalize")))
        .and(query_param("environment", "production"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "fileCount": 2 })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let uri = server.uri();
    let output = cli(
        &upload_args(
            &uri,
            &[&build.dir(".next/static"), &build.dir(".next/server")],
        ),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    succeeded(&output);

    let requests = server.received_requests().await.unwrap();
    let find = |suffix: &str| {
        requests
            .iter()
            .find(|request| request.url.path().ends_with(suffix))
            .unwrap()
    };
    let sign = decoded_body(find("/source-maps/sign"));
    assert_eq!(
        sign,
        json!({ "files": [
            {
                "path": "server/chunks/page.mjs.map",
                "sizeBytes": SERVER_MAP.len(),
                "sha256": sha256(SERVER_MAP),
                "hasSourcesContent": false,
                "hasNames": false,
                "hasFile": false,
                "mappingsPresent": true
            },
            {
                "path": "static/chunks/app.js.map",
                "sizeBytes": APP_MAP.len(),
                "sha256": sha256(APP_MAP),
                "hasSourcesContent": true,
                "hasNames": true,
                "hasFile": true,
                "mappingsPresent": true
            }
        ]})
    );
    let batch = decoded_body(find("/source-maps/batch"));
    assert_eq!(
        batch,
        json!({ "chunks": [{
            "path": "static/chunks/app.js.map",
            "offset": 0,
            "bytes": base64(APP_MAP)
        }]})
    );
    let finalize = decoded_body(find("/source-maps/finalize"));
    assert_eq!(finalize["bundler"], "webpack");
    assert_eq!(finalize["sourceFileCount"], 2);
    let files = finalize["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["path"], "server/chunks/page.mjs.map");
    assert_eq!(files[0]["chunkUrl"], "server/chunks/page.mjs");
    assert_eq!(files[0]["debugId"], "11111111-2222-4333-8444-555555555555");
    assert_eq!(files[0]["hash"], sha256(SERVER_MAP));
    assert_eq!(files[1]["path"], "static/chunks/app.js.map");
    assert_eq!(files[1]["chunkUrl"], "static/chunks/app.js");
    let derived = files[1]["debugId"].as_str().unwrap();
    assert_eq!(derived.len(), 36, "{derived}");

    let after: Vec<(PathBuf, Vec<u8>)> = build
        .files()
        .into_iter()
        .map(|file| {
            let bytes = std::fs::read(&file).unwrap();
            (file, bytes)
        })
        .collect();
    assert_eq!(before, after, "upload must never write or delete files");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sourcemaps_upload_sends_files_in_offset_chunks_without_a_batch_capability() {
    let build = next_build();
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    mount_release(&server, json!("release-token")).await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/sign")))
        .respond_with(session(json!(null), &[], &["static/chunks/app.js.map"]))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps")))
        .and(query_param("path", "static/chunks/app.js.map"))
        .and(query_param("offset", "0"))
        .and(query_param("environment", "production"))
        .and(header(
            "x-interfere-source-map-size",
            APP_MAP.len().to_string().as_str(),
        ))
        .and(header("x-interfere-upload-grant", "grant-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/finalize")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "fileCount": 1 })),
        )
        .expect(1)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &upload_args(&uri, &[&build.dir(".next/static")]),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    succeeded(&output);
    let requests = server.received_requests().await.unwrap();
    let upload = requests
        .iter()
        .find(|request| request.method.as_str() == "PUT")
        .unwrap();
    assert!(upload.headers.get("content-encoding").is_none());
    assert_eq!(upload.body, APP_MAP.as_bytes());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sourcemaps_upload_fails_when_finalize_is_not_accepted() {
    let build = next_build();
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    mount_release(&server, json!("release-token")).await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/sign")))
        .respond_with(session(
            json!(null),
            &["static/chunks/app.js.map"],
            &["static/chunks/app.js.map"],
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/finalize")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "ok": false, "fileCount": 0 })),
        )
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &upload_args(&uri, &[&build.dir(".next/static")]),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    failed(&output);
    assert!(
        stderr(&output).contains("did not accept"),
        "{}",
        stderr(&output)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sourcemaps_upload_gzips_batches_when_the_server_supports_it() {
    let build = Build::new();
    let map = format!(
        r#"{{"version":3,"sources":["a.ts"],"sourcesContent":["{}"],"mappings":"AAAA"}}"#,
        "a".repeat(30_000)
    );
    build
        .write("dist/index.js", "console.log(1);\n")
        .write("dist/index.js.map", &map);
    let server = MockServer::start().await;
    mount_config(&server, json!("cli")).await;
    mount_release(&server, json!("release-token")).await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/sign")))
        .respond_with(session(
            json!({ "version": 1, "compression": "gzip", "maxBodyBytes": 524288, "maxFiles": 32 }),
            &[],
            &["dist/index.js.map"],
        ))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/batch")))
        .and(header("content-encoding", "gzip"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "fileCount": 1 })),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/v3/releases/{SLUG}/source-maps/finalize")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "fileCount": 1 })),
        )
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &upload_args(&uri, &[&build.dir("dist")]),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    succeeded(&output);
    let requests = server.received_requests().await.unwrap();
    let batch = requests
        .iter()
        .find(|request| request.url.path().ends_with("/batch"))
        .unwrap();
    assert!(batch.body.len() < map.len());
    assert_eq!(decoded_body(batch)["chunks"][0]["bytes"], base64(&map));
}

#[test]
fn dry_runs_send_nothing_and_need_no_credential() {
    let build = next_build();
    let output = cli(&mint_args("http://127.0.0.1:9", &["--dry-run"]), &[]);
    succeeded(&output);
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["body"]["slug"], SLUG);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("Bearer"));

    let output = cli(
        &[
            "sourcemaps",
            "upload",
            "--commit",
            COMMIT,
            "--service",
            "checkout-web",
            "--dry-run",
            &build.dir(".next/static"),
        ],
        &[],
    );
    succeeded(&output);
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["files"][0]["path"], "static/chunks/app.js.map");
    assert_eq!(plan["files"][0]["chunkUrl"], "static/chunks/app.js");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sourcemaps_upload_fails_when_no_pairs_are_found() {
    let build = Build::new();
    build.write("dist/index.js", "console.log(1);\n");
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &upload_args(&uri, &[&build.dir("dist")]),
        &[("INTERFERE_SECRET_KEY", SECRET)],
    );
    failed(&output);
    assert!(stderr(&output).contains(".map"), "{}", stderr(&output));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sourcemaps_upload_refuses_non_secret_credentials_before_sending_anything() {
    let build = next_build();
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let uri = server.uri();
    let output = cli(
        &upload_args(&uri, &[&build.dir(".next/static")]),
        &[("INTERFERE_API_KEY", "interfere_pk_us_public")],
    );
    failed(&output);
    assert!(
        stderr(&output).contains("INTERFERE_API_KEY"),
        "{}",
        stderr(&output)
    );
}

fn sha256(content: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(content.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn base64(content: &str) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(content)
}
