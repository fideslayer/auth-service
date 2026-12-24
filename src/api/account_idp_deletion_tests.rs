use std::{sync::Arc, time::Duration};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{
    router,
    support_tests::{settings, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::{
    config::{IdpUserDeletion, Settings},
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::InMemoryWorkspaceRepository,
};

fn app(mode: IdpUserDeletion, management_credentials: bool) -> axum::Router {
    let mut settings: Settings = settings();
    settings.idp_user_deletion = mode;
    if !management_credentials {
        settings.management_client_id = None;
        settings.management_client_secret = None;
    }
    router(
        Arc::new(settings),
        reqwest::Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap(),
        Arc::new(InMemoryWorkspaceRepository::new()),
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

fn delete_account(bearer: &str) -> Request<Body> {
    Request::delete("/v1/account")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {bearer}"))
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn none_mode_returns_204_without_calling_the_management_api() {
    // No management credentials: the Auth0 path would fail with 500 if it ran.
    let response = app(IdpUserDeletion::None, false)
        .oneshot(delete_account(&token(valid_claims())))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn none_mode_still_requires_a_valid_bearer_token() {
    let response = app(IdpUserDeletion::None, false)
        .oneshot(delete_account("not-a-jwt"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn auth0_mode_still_needs_management_credentials() {
    let response = app(IdpUserDeletion::Auth0, false)
        .oneshot(delete_account(&token(valid_claims())))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn none_mode_logs_the_subject_that_the_admin_must_remove() {
    let (logs, _guard) = crate::log_buffer::LogBuffer::capture();
    app(IdpUserDeletion::None, false)
        .oneshot(delete_account(&token(valid_claims())))
        .await
        .unwrap();

    let text = logs.text();
    assert!(text.contains("IdP user kept"), "{text}");
    // The subject `token` adds by default.
    assert!(text.contains("auth0|integration"), "{text}");
}
