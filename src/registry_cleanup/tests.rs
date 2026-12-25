use std::{sync::atomic::Ordering, time::Duration};

use axum::http::StatusCode;

use super::{
    delete_with_settings,
    hosted_delete::delete_hosted,
    mock_registry::{hosted, settings, start_gated_registry, start_registry, verified_claims},
    MAX_CONCURRENT_DELETES,
};
use crate::{outbound_trace::test_support::in_upstream_trace, workspaces::SoleOwnedWorkspace};

const USER: &str = "auth0|owner";

#[tokio::test]
async fn delete_sends_the_ordinary_registry_token_of_the_user_for_one_workspace() {
    let (base_url, registry) = start_registry(&[StatusCode::NO_CONTENT]).await;
    let (settings, public_key) = settings(&base_url);
    let workspace = hosted("workspace_1");

    delete_with_settings(
        &reqwest::Client::new(),
        &settings,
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

#[tokio::test]
async fn the_registry_delete_carries_traceparent_and_no_tracestate() {
    let (base_url, registry) = start_registry(&[StatusCode::NO_CONTENT]).await;
    let (settings, _) = settings(&base_url);

    let outcome = in_upstream_trace(delete_hosted(
        &reqwest::Client::new(),
        &settings,
        USER,
        "workspace_1",
        Duration::ZERO,
    ))
    .await;

    assert!(outcome.is_ok());
    let requests = registry.requests.lock().unwrap();
    let traceparent = requests[0].traceparent.as_deref().expect("traceparent");
    assert!(traceparent.starts_with("00-4bf92f3577b34da6a3ce929d0e0e4736-"));
    assert_eq!(requests[0].tracestate, None);
}

#[tokio::test]
async fn workspace_deletes_overlap_but_never_exceed_the_limit() {
    let workspaces: Vec<SoleOwnedWorkspace> =
        (1..=6).map(|n| hosted(&format!("workspace_{n}"))).collect();
    let refs: Vec<&SoleOwnedWorkspace> = workspaces.iter().collect();
    // Requests are released in pairs. Serial deletes never pair up, so the timeout ends the
    // test as a failure instead of hanging. It is an upper bound, not a sleep.
    let (base_url, registry) = start_gated_registry(2).await;
    let (settings, _) = settings(&base_url);

    tokio::time::timeout(
        Duration::from_secs(10),
        delete_with_settings(
            &reqwest::Client::new(),
            &settings,
            USER,
            &refs,
            Duration::ZERO,
        ),
    )
    .await
    .expect("deletes overlap: a serial loop would never pair two requests");

    assert_eq!(
        registry.requests.lock().unwrap().len(),
        6,
        "every workspace"
    );
    let peak = registry.peak.load(Ordering::SeqCst);
    assert!(peak > 1, "the deletes overlap, peak {peak}");
    assert!(
        peak <= MAX_CONCURRENT_DELETES,
        "the limit holds, peak {peak}"
    );
}
