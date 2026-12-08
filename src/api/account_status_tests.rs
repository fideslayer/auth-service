use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

use super::{
    support_tests::{app, authorize_body, merge_object, request_with_service_key, valid_claims},
    tokens_tests::token,
};

#[tokio::test]
async fn authorize_endpoint_rejects_unknown_account_status_claim() {
    let mut claims = valid_claims();
    merge_object(
        &mut claims,
        json!({"https://fideslayer.com/account_status": "pending_review"}),
    );
    let request = request_with_service_key(
        Request::post("/v1/authorize")
            .header("authorization", format!("Bearer {}", token(claims)))
            .header("content-type", "application/json")
            .body(authorize_body())
            .unwrap(),
    );

    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
