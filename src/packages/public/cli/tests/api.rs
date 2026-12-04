use std::process::{Command, Output};

use serde_json::{json, Value};
use wiremock::{
    matchers::{body_json, header, method, path, query_param, query_param_is_missing},
    Mock, MockServer, ResponseTemplate,
};

fn api(args: &[&str], workspace: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_interfere"));
    for (name, _) in std::env::vars().filter(|(name, _)| name.starts_with("INTERFERE_")) {
        command.env_remove(name);
    }
    command
        .arg("api")
        .args(args)
        .env("INTERFERE_ENVIRONMENT", "production")
        .env("INTERFERE_ACCESS_TOKEN", "cli-test-token");
    if let Some(slug) = workspace {
        command.env("INTERFERE_WORKSPACE", slug);
    }
    command.output().unwrap()
}

fn documents(output: &Output) -> Vec<Value> {
    serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter::<Value>()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn succeeded(output: &Output) {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn api_is_discoverable_with_gh_style_flags() {
    let root = Command::new(env!("CARGO_BIN_EXE_interfere"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(root.status.success());
    let help = String::from_utf8(root.stdout).unwrap();
    assert!(
        help.lines()
            .any(|line| line.trim_start().starts_with("api ")),
        "{help}"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_interfere"))
        .args(["api", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    for flag in [
        "--raw-field",
        "--field",
        "--input",
        "--header",
        "--paginate",
        "--include",
        "--workspace",
        "{workspace}",
    ] {
        assert!(help.contains(flag), "missing {flag}: {help}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_substitutes_the_workspace_and_sends_typed_fields_as_json() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v3/workspaces/acme/queries/problems.getById"))
        .and(header("Authorization", "Bearer cli-test-token"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "args": { "problemId": "example", "limit": 5, "open": true, "note": null, "tags": ["a", "b"] }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "example" })))
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "POST",
            "/v3/workspaces/{workspace}/queries/problems.getById",
            "-f",
            "args[problemId]=example",
            "-F",
            "args[limit]=5",
            "-F",
            "args[open]=true",
            "-F",
            "args[note]=null",
            "-f",
            "args[tags][]=a",
            "-f",
            "args[tags][]=b",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        Some("acme"),
    );
    succeeded(&output);
    assert_eq!(documents(&output), vec![json!({ "id": "example" })]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_workspace_flag_overrides_the_environment() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/workspaces/other/services"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "GET",
            "/v3/workspaces/{workspaceSlug}/services",
            "--workspace",
            "other",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        Some("acme"),
    );
    succeeded(&output);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_get_sends_fields_as_query_parameters() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/findings/f1/traces"))
        .and(query_param("limit", "2"))
        .and(query_param("environment", "production"))
        .and(header("Authorization", "Bearer cli-test-token"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "cursor": null, "traces": [] })),
        )
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "get",
            "/v3/findings/f1/traces",
            "-F",
            "limit=2",
            "-f",
            "environment=production",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        None,
    );
    succeeded(&output);
    assert_eq!(
        documents(&output),
        vec![json!({ "cursor": null, "traces": [] })]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_reads_the_request_body_from_input() {
    let server = MockServer::start().await;
    let body = json!({ "args": { "problemId": "from-file" } });
    Mock::given(method("POST"))
        .and(path("/v3/workspaces/acme/queries/problems.getById"))
        .and(body_json(&body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true })))
        .expect(1)
        .mount(&server)
        .await;
    let file =
        std::env::temp_dir().join(format!("interfere-api-input-{}.json", std::process::id()));
    std::fs::write(&file, body.to_string()).unwrap();
    let output = api(
        &[
            "POST",
            "/v3/workspaces/acme/queries/problems.getById",
            "--input",
            file.to_str().unwrap(),
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        None,
    );
    std::fs::remove_file(&file).unwrap();
    succeeded(&output);
    assert_eq!(documents(&output), vec![json!({ "ok": true })]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_include_prints_the_status_line_and_headers_before_the_body() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/workspaces"))
        .and(header("X-Trace", "abc"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-request-id", "req-1")
                .set_body_json(json!([{ "slug": "acme" }])),
        )
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "GET",
            "/v3/workspaces",
            "--include",
            "-H",
            "X-Trace: abc",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        None,
    );
    succeeded(&output);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let (head, body) = stdout.split_once("\n\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK"), "{stdout}");
    assert!(
        head.lines().any(|line| line == "x-request-id: req-1"),
        "{stdout}"
    );
    let parsed: Value = serde_json::from_str(body).unwrap();
    assert_eq!(parsed, json!([{ "slug": "acme" }]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_paginate_follows_a_scalar_cursor_and_queries_each_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/findings/f1/traces"))
        .and(query_param_is_missing("cursor"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "cursor": "page-2", "traces": [{ "id": 1 }, { "id": 2 }] })),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v3/findings/f1/traces"))
        .and(query_param("cursor", "page-2"))
        .and(query_param("limit", "2"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "cursor": null, "traces": [{ "id": 3 }] })),
        )
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "GET",
            "/v3/findings/f1/traces",
            "-F",
            "limit=2",
            "--paginate",
            "--query",
            "traces[*].id",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        None,
    );
    succeeded(&output);
    assert_eq!(documents(&output), vec![json!([1, 2]), json!([3])]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_paginate_spreads_an_object_cursor_into_query_parameters() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/workspaces/acme/consumers/u1/sessions"))
        .and(query_param_is_missing("cursor_session_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sessions": [{ "sessionId": "s1" }],
            "hasMore": true,
            "cursor": { "cursor_last_event_at": "2026-12-01 00:00:00", "cursor_session_id": "s1" }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v3/workspaces/acme/consumers/u1/sessions"))
        .and(query_param("cursor_last_event_at", "2026-12-01 00:00:00"))
        .and(query_param("cursor_session_id", "s1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "sessions": [{ "sessionId": "s2" }],
            "hasMore": false,
            "cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "GET",
            "/v3/workspaces/{workspace}/consumers/u1/sessions",
            "--paginate",
            "--query",
            "sessions[*].sessionId",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        Some("acme"),
    );
    succeeded(&output);
    assert_eq!(documents(&output), vec![json!(["s1"]), json!(["s2"])]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_reports_http_errors_with_a_nonzero_exit() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/workspaces/acme/services"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "message": "Not found" })))
        .expect(1)
        .mount(&server)
        .await;
    let output = api(
        &[
            "GET",
            "/v3/workspaces/{workspace}/services",
            "--base-url",
            &server.uri(),
            "--format",
            "json",
        ],
        Some("acme"),
    );
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(error["error"]["message"].as_str().is_some(), "{error}");
}

#[test]
fn api_dry_run_describes_the_request_without_credentials() {
    let output = api(
        &[
            "POST",
            "/v3/workspaces/{workspace}/queries/problems.getById",
            "-f",
            "args[problemId]=example",
            "--dry-run",
            "--base-url",
            "http://127.0.0.1:1",
        ],
        Some("acme"),
    );
    succeeded(&output);
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["dryRun"], true);
    assert_eq!(plan["method"], "POST");
    assert_eq!(
        plan["url"],
        "http://127.0.0.1:1/v3/workspaces/acme/queries/problems.getById"
    );
    assert_eq!(plan["body"], json!({ "args": { "problemId": "example" } }));
    assert!(!plan.to_string().contains("cli-test-token"));
}

#[test]
fn api_dry_run_uses_the_selected_environment() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_interfere"));
    for (name, _) in std::env::vars().filter(|(name, _)| name.starts_with("INTERFERE_")) {
        command.env_remove(name);
    }
    let output = command
        .args(["api", "GET", "/v3/workspaces", "--dry-run"])
        .env("INTERFERE_ENVIRONMENT", "preview")
        .output()
        .unwrap();
    succeeded(&output);
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        plan["url"],
        "https://api.preview.interfere.com/v3/workspaces"
    );
}

#[test]
fn api_refuses_absolute_urls_so_credentials_stay_on_the_api_host() {
    let output = api(
        &["GET", "https://example.com/v3/workspaces", "--dry-run"],
        None,
    );
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("cli-test-token"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("cli-test-token"));
}

#[test]
fn api_requires_a_workspace_for_the_workspace_placeholder() {
    let output = api(
        &["GET", "/v3/workspaces/{workspace}/services", "--dry-run"],
        None,
    );
    assert!(!output.status.success());
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("--workspace"), "{text}");
}
