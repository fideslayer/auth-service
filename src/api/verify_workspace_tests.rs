use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{
    support_tests::{response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
    verify_fga_tests::app_with_archived_workspace_membership,
};

#[tokio::test]
async fn verify_endpoint_provisions_a_default_workspace_for_an_archived_only_membership() {
    let (app, calls) = app_with_archived_workspace_membership().await;
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .body(Body::empty())
        .expect("request");

    let response = app.oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let workspace_ids = response_body(response).await["workspace_ids"]
        .as_array()
        .expect("workspace IDs")
        .clone();
    assert_eq!(workspace_ids.len(), 1);
    uuid::Uuid::parse_str(workspace_ids[0].as_str().expect("workspace ID"))
        .expect("workspace ID is a bare UUID");
    assert_eq!(calls.lock().expect("calls lock").len(), 1);
}
