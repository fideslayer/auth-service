use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::Value;
use tower::ServiceExt;

use super::{
    router,
    support_tests::{request_with_service_key, response_body},
};
use crate::{
    auth::github_oidc_tests::{claims, settings, sign},
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::InMemoryWorkspaceRepository,
};

fn app() -> axum::Router {
    router(
        Arc::new(settings()),
        reqwest::Client::new(),
        Arc::new(InMemoryWorkspaceRepository::new()),
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

fn github_request(token: &str) -> Request<Body> {
    Request::post("/v1/github-actions/verify")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .expect("request")
}

#[tokio::test]
async fn github_verify_returns_run_claims_with_service_key() {
    let request = request_with_service_key(github_request(&sign(&claims())));

    let response = app().oneshot(request).await.expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_body(response).await;
    assert_eq!(body["repository"], "fideslayer/auth-service");
    assert_eq!(body["repository_id"], "1001");
    assert_eq!(body["ref"], "refs/pull/7/merge");
    assert_eq!(body["run_id"], "3003");
}

#[tokio::test]
async fn github_verify_rejects_missing_or_wrong_service_key() {
    let token = sign(&claims());
    let mut wrong_key = github_request(&token);
    wrong_key
        .headers_mut()
        .insert("x-auth-service-key", "wrong-key".parse().unwrap());

    for request in [github_request(&token), wrong_key] {
        let response = app().oneshot(request).await.expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
