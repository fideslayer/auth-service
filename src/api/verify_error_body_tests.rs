//! `/v1/verify` answers an authentication failure with a safe JSON error body.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::{
    support_tests::{app, response_body, SERVICE_KEY},
    tokens_tests::token,
};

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
        assert_unauthorized_body(response).await;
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
    assert_unauthorized_body(response).await;
}

async fn assert_unauthorized_body(response: axum::response::Response) {
    let mut body = response_body(response).await;
    assert!(body.as_object_mut().unwrap().remove("trace_id").is_some());
    assert_eq!(body["error"], "unauthorized");
    assert_eq!(
        body.as_object().unwrap().len(),
        2,
        "only error and hint remain"
    );
}
