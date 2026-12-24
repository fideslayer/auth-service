use std::{sync::Arc, time::Duration};

use axum::http::StatusCode;

use crate::{log_buffer::LogBuffer, outbound::upstream};

use super::{
    delete_with_settings,
    hosted_delete::delete_hosted,
    mock_registry::{hosted, settings, start_registry},
};

const USER: &str = "auth0|owner";

#[tokio::test]
async fn a_client_error_that_cannot_recover_is_not_retried() {
    for status in [
        StatusCode::BAD_REQUEST,
        StatusCode::UNAUTHORIZED,
        StatusCode::FORBIDDEN,
    ] {
        let (base_url, registry) = start_registry(&[status, status, status]).await;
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
        assert_eq!(registry.requests.lock().unwrap().len(), 1, "{status}");
    }
}

#[tokio::test]
async fn a_failed_workspace_does_not_stop_the_next_one() {
    let (base_url, registry) = start_registry(&[StatusCode::FORBIDDEN]).await;
    let (settings, _) = settings(&base_url);
    let (first, second) = (hosted("workspace_a"), hosted("workspace_b"));

    delete_with_settings(
        &reqwest::Client::new(),
        Arc::new(settings),
        USER,
        &[&first, &second],
        Duration::ZERO,
    )
    .await;

    let requests = registry.requests.lock().unwrap();
    assert_eq!(requests.len(), 2, "the second workspace is still tried");
    assert_eq!(requests[0].path, "/api/v1/workspaces/workspace_a");
    assert_eq!(requests[1].path, "/api/v1/workspaces/workspace_b");
}

#[tokio::test]
async fn a_failed_cleanup_logs_the_workspace_and_registry_delete_failed_without_the_token() {
    let (logs, _guard) = LogBuffer::capture();
    let failing = StatusCode::INTERNAL_SERVER_ERROR;
    let (base_url, registry) = start_registry(&[failing, failing, failing]).await;
    let (settings, _) = settings(&base_url);
    let workspace = hosted("workspace_1");

    delete_with_settings(
        &reqwest::Client::new(),
        Arc::new(settings),
        USER,
        &[&workspace],
        Duration::ZERO,
    )
    .await;

    assert_eq!(registry.requests.lock().unwrap().len(), 3, "3 attempts");
    let text = logs.text();
    let error_line = text
        .lines()
        .find(|line| line.contains("registry_delete_failed"))
        .expect("an error line with registry_delete_failed");
    assert!(error_line.contains("ERROR"));
    assert!(error_line.contains("workspace_1"));
    let token = registry.requests.lock().unwrap()[0]
        .authorization
        .clone()
        .unwrap();
    assert!(!text.contains(token.trim_start_matches("Bearer ")));
}

#[tokio::test]
async fn an_unreachable_registry_logs_the_cause_and_upstream_without_the_url() {
    let (logs, _guard) = LogBuffer::capture();
    let (settings, _) = settings("http://127.0.0.1:1");
    let workspace = hosted("workspace_1");

    delete_with_settings(
        &reqwest::Client::new(),
        Arc::new(settings),
        USER,
        &[&workspace],
        Duration::ZERO,
    )
    .await;

    let text = logs.text();
    assert!(text.contains(upstream::REGISTRY_DELETE), "{text}");
    assert!(text.contains("Connection refused"), "{text}");
    assert!(!text.contains("127.0.0.1"), "{text}");
}
