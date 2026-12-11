use axum::{
    body::{to_bytes, Body},
    http::{header::CONTENT_TYPE, Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::support_tests::{app, response_body};

#[tokio::test]
async fn health_endpoint_returns_public_contract() {
    let response = app()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"ok": true, "service": "fideslayer-auth-service"})
    );
}

#[tokio::test]
async fn health_head_returns_json_content_type_without_body() {
    let response = app()
        .oneshot(Request::head("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("application/json"),
        "HEAD /health must send a Content-Type of application/json"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert!(body.is_empty());
}

#[tokio::test]
async fn health_endpoint_rejects_wrong_method() {
    let response = app()
        .oneshot(Request::post("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn private_endpoints_reject_wrong_methods() {
    for (method, path) in [
        ("GET", "/v1/verify"),
        ("GET", "/v1/authorize"),
        ("GET", "/v1/account"),
        ("POST", "/v1/me/custom-agent/capabilities"),
        ("PATCH", "/v1/me/custom-agent/capabilities"),
        ("DELETE", "/v1/me/custom-agent/capabilities"),
        ("DELETE", "/v1/workspaces"),
        (
            "POST",
            "/v1/workspaces/00000000-0000-0000-0000-000000000000",
        ),
        ("GET", "/v1/workspaces/default"),
        (
            "GET",
            "/v1/workspaces/00000000-0000-0000-0000-000000000000/archive",
        ),
        (
            "DELETE",
            "/v1/workspaces/00000000-0000-0000-0000-000000000000/memberships",
        ),
        (
            "POST",
            "/v1/workspaces/00000000-0000-0000-0000-000000000000/memberships/user_123",
        ),
        ("GET", "/v1/service/workspace-actions/check"),
    ] {
        let response = app()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::METHOD_NOT_ALLOWED,
            "method: {method}, path: {path}"
        );
    }
}
