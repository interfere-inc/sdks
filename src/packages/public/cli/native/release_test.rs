use serde_json::json;

use super::{
    apply_environment, derive_release_slug, destination, destination_provider, is_workspace_secret,
    normalize_environment, parse_commit,
};

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        vars.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_string())
    }
}

#[test]
fn slug_matches_derive_release_slug_from_interfere_types() {
    assert_eq!(
        derive_release_slug("9F86D081884C7D659A2FEAA0C55AD015A3BF4F1B"),
        "rel_9f86d081884c7d65"
    );
}

#[test]
fn commit_must_be_a_full_hex_sha() {
    assert_eq!(
        parse_commit(" 9F86D081884C7D659A2FEAA0C55AD015A3BF4F1B ").unwrap(),
        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b"
    );
    for invalid in [
        "9f86d08",
        "zf86d081884c7d659a2feaa0c55ad015a3bf4f1b",
        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b0",
    ] {
        assert!(parse_commit(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn only_workspace_secrets_are_accepted() {
    for secret in [
        "interfere_secret_us_abc",
        "interfere_secret_eu_abc",
        "interfere_ak_abc",
    ] {
        assert!(is_workspace_secret(secret), "{secret}");
    }
    for other in [
        "interfere_pk_us_abc",
        "eyJhbGciOiJFZERTQSJ9.a.b",
        "sk_live_abc",
    ] {
        assert!(!is_workspace_secret(other), "{other}");
    }
}

#[test]
fn environment_is_trimmed_lowercased_and_bounded() {
    assert_eq!(
        normalize_environment(Some(" Production "), &env(&[])).unwrap(),
        Some("production".into())
    );
    assert_eq!(
        normalize_environment(None, &env(&[("VERCEL_ENV", "Preview")])).unwrap(),
        Some("preview".into())
    );
    assert_eq!(
        normalize_environment(None, &env(&[("INTERFERE_ENVIRONMENT", "preview")])).unwrap(),
        None
    );
    assert!(normalize_environment(Some(&"x".repeat(33)), &env(&[])).is_err());
}

#[test]
fn provider_follows_the_configured_destination_then_the_build_environment() {
    assert_eq!(
        destination_provider(Some("cloudflare"), &env(&[("VERCEL", "1")])),
        "cloudflare"
    );
    assert_eq!(
        destination_provider(Some("github"), &env(&[("VERCEL", "1")])),
        "vercel"
    );
    assert_eq!(
        destination_provider(None, &env(&[("WORKERS_CI", "1")])),
        "cloudflare"
    );
    assert_eq!(
        destination_provider(None, &env(&[("CF_PAGES", "1")])),
        "cloudflare"
    );
    assert_eq!(destination_provider(None, &env(&[])), "cli");
}

#[test]
fn destinations_match_the_build_tools_resolvers() {
    let slug = "rel_9f86d081884c7d65";
    assert_eq!(
        destination(
            "cli",
            slug,
            &env(&[("INTERFERE_DEPLOYMENT_URL", "https://a.example")])
        ),
        json!({
            "deploymentUrl": "https://a.example",
            "destinationReleaseId": slug,
            "environment": null,
            "provider": "cli"
        })
    );
    assert_eq!(
        destination(
            "vercel",
            slug,
            &env(&[
                ("VERCEL_DEPLOYMENT_ID", "dpl_1"),
                ("VERCEL_URL", "app.vercel.app"),
                ("VERCEL_TARGET_ENV", "staging")
            ])
        ),
        json!({
            "deploymentId": "dpl_1",
            "deploymentUrl": "https://app.vercel.app",
            "destinationReleaseId": "dpl_1",
            "environment": "staging",
            "environmentName": "staging",
            "environmentTarget": "staging",
            "provider": "vercel"
        })
    );
    assert_eq!(
        destination(
            "cloudflare",
            slug,
            &env(&[
                (
                    "CF_VERSION_METADATA",
                    r#"{"id":"v_meta","tag":"production"}"#
                ),
                ("CF_WORKER_NAME", "api"),
                ("CLOUDFLARE_ACCOUNT_ID", "acc"),
                ("WORKERS_CI_DEPLOY_URL", "api.workers.dev"),
            ])
        ),
        json!({
            "accountId": "acc",
            "deploymentUrl": "https://api.workers.dev",
            "destinationReleaseId": "v_meta",
            "environment": "production",
            "environmentName": "production",
            "environmentTarget": "production",
            "provider": "cloudflare",
            "scriptName": "api",
            "versionId": "v_meta"
        })
    );
}

#[test]
fn deploy_environment_overrides_the_destination_like_apply_deploy_environment() {
    let mut cli = json!({ "provider": "cli", "environment": null });
    apply_environment(&mut cli, Some("production"));
    assert_eq!(
        cli,
        json!({ "provider": "cli", "environment": "production" })
    );

    let mut vercel = json!({ "provider": "vercel", "environment": "preview" });
    apply_environment(&mut vercel, Some("production"));
    assert_eq!(
        vercel,
        json!({
            "provider": "vercel",
            "environment": "production",
            "environmentName": "production",
            "environmentTarget": "production"
        })
    );

    let mut untouched = json!({ "provider": "vercel", "environment": "preview" });
    apply_environment(&mut untouched, None);
    assert_eq!(
        untouched,
        json!({ "provider": "vercel", "environment": "preview" })
    );
}
