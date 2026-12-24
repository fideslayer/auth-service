use axum::{
    body::Body,
    http::{HeaderValue, Request, StatusCode},
};
use jsonwebtoken::Algorithm;
use serde_json::json;
use tower::ServiceExt;

use super::{
    support_tests::{app, app_with_seeded_memberships, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::{token, token_with_algorithm, token_with_secret, token_without_sub},
};
use crate::workspaces::WorkspaceRole;

#[tokio::test]
async fn verify_endpoint_rejects_missing_and_invalid_service_key() {
    for service_key in [None, Some("wrong-key")] {
        let mut request = Request::post("/v1/verify").body(Body::empty()).unwrap();
        if let Some(key) = service_key {
            request
                .headers_mut()
                .insert("x-auth-service-key", key.parse().unwrap());
        }
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn verify_endpoint_rejects_a_non_utf8_service_key() {
    let mut request = Request::post("/v1/verify").body(Body::empty()).unwrap();
    request.headers_mut().insert(
        "x-auth-service-key",
        HeaderValue::from_bytes(b"\xff").expect("header value"),
    );

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn verify_endpoint_rejects_missing_and_malformed_bearer_tokens() {
    for authorization in [None, Some("Basic not-a-bearer"), Some("Bearer ")] {
        let mut request = Request::post("/v1/verify")
            .header("x-auth-service-key", SERVICE_KEY)
            .body(Body::empty())
            .unwrap();
        if let Some(value) = authorization {
            request
                .headers_mut()
                .insert("authorization", value.parse().unwrap());
        }
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn verify_endpoint_returns_safe_error_body_for_authentication_failures() {
    let requests = [
        Request::post("/v1/verify").body(Body::empty()).unwrap(),
        Request::post("/v1/verify")
            .header("x-auth-service-key", SERVICE_KEY)
            .header("authorization", "Bearer invalid")
            .body(Body::empty())
            .unwrap(),
    ];

    for request in requests {
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            response_body(response).await,
            json!({"error": "unauthorized", "hint": "Sign in again, or check the credentials you send, then retry."})
        );
    }
}

#[tokio::test]
async fn verify_endpoint_rejects_a_non_boolean_email_verified_claim() {
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header(
            "authorization",
            format!("Bearer {}", token(json!({"email_verified": "true"}))),
        )
        .body(Body::empty())
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response_body(response).await,
        json!({"error": "unauthorized", "hint": "Sign in again, or check the credentials you send, then retry."})
    );
}

#[tokio::test]
async fn verify_endpoint_derives_mcp_capabilities_from_workspace_membership() {
    let app = app_with_seeded_memberships(
        &["workspace_1"],
        &[("workspace_1", "auth0|integration", WorkspaceRole::Member)],
    );
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body["requested_capabilities"], json!([]));
    assert_eq!(body["effective_capabilities"], json!(["read", "write"]));
    assert_eq!(body["can_request_write"], true);
}

#[tokio::test]
async fn verify_endpoint_rejects_invalid_signature_issuer_audience_expiration_and_algorithm() {
    let cases = [
        (
            "signature",
            token_with_secret(valid_claims(), b"wrong-secret"),
        ),
        ("issuer", token(json!({"iss": "https://wrong.example/"}))),
        ("audience", token(json!({"aud": "wrong-audience"}))),
        (
            "expiration",
            token(json!({"exp": jiff::Timestamp::now().as_second() - 300})),
        ),
        (
            "algorithm",
            token_with_algorithm(valid_claims(), Algorithm::HS384),
        ),
        ("missing_sub", token_without_sub()),
    ];

    for (name, bearer) in cases {
        let request = Request::post("/v1/verify")
            .header("x-auth-service-key", SERVICE_KEY)
            .header("authorization", format!("Bearer {bearer}"))
            .body(Body::empty())
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "case: {name}");
    }
}
