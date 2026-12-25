//! A revoked machine subject gets no default workspace from `POST /v1/verify`.

use super::{
    mcp_agent_key_tests::repository,
    support_tests::{app_with_repository, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::workspaces::GrantRepository;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn a_revoked_machine_subject_gets_no_default_workspace() {
    let repository = repository();
    let mut claims = valid_claims();
    claims["sub"] = json!("api|revoked");
    claims["gty"] = json!("client-credentials");
    claims
        .as_object_mut()
        .unwrap()
        .remove("https://fideslayer.com/workspace_ids");
    let response = app_with_repository(repository.clone())
        .oneshot(
            Request::post("/v1/verify")
                .header("x-auth-service-key", SERVICE_KEY)
                .header("authorization", format!("Bearer {}", token(claims)))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body["credential_type"], json!("api_token"));
    assert_eq!(body["workspace_ids"], json!([]));
    assert!(repository
        .list_principal_workspaces("api|revoked")
        .await
        .unwrap()
        .is_empty());
}
