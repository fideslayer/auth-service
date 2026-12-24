use std::{sync::Arc, time::Duration};

use axum::http::StatusCode;

use super::{
    delete_with_settings,
    hosted_delete::delete_hosted,
    mock_registry::{hosted, settings, start_registry, verified_claims},
};

const USER: &str = "auth0|owner";

#[tokio::test]
async fn delete_sends_the_ordinary_registry_token_of_the_user_for_one_workspace() {
    let (base_url, registry) = start_registry(&[StatusCode::NO_CONTENT]).await;
    let (settings, public_key) = settings(&base_url);
    let workspace = hosted("workspace_1");

    delete_with_settings(
        &reqwest::Client::new(),
        Arc::new(settings),
        USER,
        &[&workspace],
        Duration::ZERO,
    )
    .await;

    let requests = registry.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "DELETE");
    assert_eq!(requests[0].path, "/api/v1/workspaces/workspace_1");
    let claims = verified_claims(
        requests[0].authorization.as_deref().expect("bearer token"),
        &public_key,
        &base_url,
    );
    assert_eq!(claims["sub"], USER);
    assert_eq!(claims["workspace_id"], "workspace_1");
    assert_eq!(claims["aud"], base_url);
    assert!(claims.get("scope").is_none(), "no scope claim: {claims}");
}

#[tokio::test]
async fn a_transient_failure_is_retried_until_the_registry_answers() {
    let (base_url, registry) =
        start_registry(&[StatusCode::INTERNAL_SERVER_ERROR, StatusCode::NO_CONTENT]).await;
    let (settings, _) = settings(&base_url);

    let outcome = delete_hosted(
        &reqwest::Client::new(),
        &settings,
        USER,
        "workspace_1",
        Duration::ZERO,
    )
    .await;

    assert!(outcome.is_ok());
    assert_eq!(registry.requests.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_missing_workspace_on_the_registry_counts_as_deleted() {
    let (base_url, registry) = start_registry(&[StatusCode::NOT_FOUND]).await;
    let (settings, _) = settings(&base_url);

    let outcome = delete_hosted(
        &reqwest::Client::new(),
        &settings,
        USER,
        "workspace_1",
        Duration::ZERO,
    )
    .await;

    assert!(outcome.is_ok());
    assert_eq!(registry.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_permanent_server_failure_stops_after_three_attempts() {
    let failing = StatusCode::INTERNAL_SERVER_ERROR;
    let (base_url, registry) = start_registry(&[failing, failing, failing, failing]).await;
    let (settings, _) = settings(&base_url);

    let outcome = delete_hosted(
        &reqwest::Client::new(),
        &settings,
        USER,
        "workspace_1",
        Duration::ZERO,
    )
    .await;

    assert!(outcome.is_err());
    assert_eq!(registry.requests.lock().unwrap().len(), 3);
}
