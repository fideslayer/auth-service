use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::{
    router,
    support_tests::{response_body, settings, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::{
    user_capabilities::InMemoryUserCapabilityRepository, workspaces::InMemoryWorkspaceRepository,
};

const WEB_CLIENT_ID: &str = "web-app-client";

fn app_with_web_client_id() -> axum::Router {
    let mut settings = settings();
    settings.web_client_id = Some(WEB_CLIENT_ID.to_string());
    router(
        Arc::new(settings),
        reqwest::Client::new(),
        Arc::new(InMemoryWorkspaceRepository::new()),
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

async fn verify_with_claims(app: axum::Router, claims: serde_json::Value) -> serde_json::Value {
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(claims)))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    response_body(response).await
}

#[tokio::test]
async fn verify_endpoint_marks_a_web_app_token_as_session() {
    let mut claims = valid_claims();
    claims["azp"] = json!(WEB_CLIENT_ID);

    let body = verify_with_claims(app_with_web_client_id(), claims).await;

    assert_eq!(body["client_id"], json!(WEB_CLIENT_ID));
    assert_eq!(body["credential_type"], json!("session"));
}

#[tokio::test]
async fn verify_endpoint_marks_a_machine_token_as_api_token() {
    let mut claims = valid_claims();
    claims["azp"] = json!("machine-client");
    claims["gty"] = json!("client-credentials");

    let body = verify_with_claims(app_with_web_client_id(), claims).await;

    assert_eq!(body["client_id"], json!("machine-client"));
    assert_eq!(body["credential_type"], json!("api_token"));
}

#[tokio::test]
async fn verify_endpoint_omits_client_fields_when_azp_is_absent() {
    let body = verify_with_claims(app_with_web_client_id(), valid_claims()).await;

    assert!(body.get("client_id").is_none());
    assert!(body.get("credential_type").is_none());
    assert_eq!(body["user_id"], json!("auth0|integration"));
}

#[tokio::test]
async fn verify_endpoint_omits_credential_type_for_another_interactive_client() {
    let mut claims = valid_claims();
    claims["azp"] = json!("other-app");

    let body = verify_with_claims(app_with_web_client_id(), claims).await;

    assert_eq!(body["client_id"], json!("other-app"));
    assert!(body.get("credential_type").is_none());
}

#[tokio::test]
async fn verify_endpoint_omits_credential_type_when_web_client_id_is_unset() {
    let mut claims = valid_claims();
    claims["azp"] = json!(WEB_CLIENT_ID);
    let app = router(
        Arc::new(settings()),
        reqwest::Client::new(),
        Arc::new(InMemoryWorkspaceRepository::new()),
        Arc::new(InMemoryUserCapabilityRepository::default()),
    );

    let body = verify_with_claims(app, claims).await;

    assert_eq!(body["client_id"], json!(WEB_CLIENT_ID));
    assert!(body.get("credential_type").is_none());
}

#[tokio::test]
async fn verify_endpoint_omits_client_id_for_unsafe_azp() {
    let mut claims = valid_claims();
    claims["azp"] = json!("bad client<script>");

    let body = verify_with_claims(app_with_web_client_id(), claims).await;

    assert!(body.get("client_id").is_none());
    assert!(body.get("credential_type").is_none());
}
