use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{
    support_tests::{app, request_with_service_key, valid_claims},
    tokens_tests::token,
};

#[tokio::test]
async fn create_owner_relationship_requires_a_workspace_boundary() {
    let request = request_with_service_key(
        Request::post("/v1/resources/owner")
            .header("authorization", format!("Bearer {}", token(valid_claims())))
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"resource_type":"system","resource_id":"google"}"#,
            ))
            .expect("request"),
    );

    let response = app().oneshot(request).await.expect("response");

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn create_owner_relationship_rejects_a_workspace_outside_the_verified_principal() {
    let request = request_with_service_key(
        Request::post("/v1/resources/owner")
            .header("authorization", format!("Bearer {}", token(valid_claims())))
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"resource_type":"system","resource_id":"google","workspace_id":"other-workspace"}"#,
            ))
            .expect("request"),
    );

    let response = app().oneshot(request).await.expect("response");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
