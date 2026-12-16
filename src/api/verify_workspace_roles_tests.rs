use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;

use super::{
    support_tests::{app, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};

fn verify_request(claims: Value) -> Request<Body> {
    Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(claims)))
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn verify_endpoint_projects_the_workspace_roles_claim_onto_the_principal() {
    let mut claims = valid_claims();
    claims["https://fideslayer.com/workspace_roles"] = json!({"workspace_1": "owner"});

    let response = app().oneshot(verify_request(claims)).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await["workspace_roles"],
        json!({"workspace_1": "owner"})
    );
}

#[tokio::test]
async fn verify_endpoint_resolves_workspace_roles_from_the_database_when_the_claim_is_absent() {
    let response = app().oneshot(verify_request(valid_claims())).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    let id = body["workspace_ids"][0].as_str().unwrap();
    assert_eq!(body["workspace_roles"], json!({ id: "owner" }));
}

#[tokio::test]
async fn verify_endpoint_ignores_a_malformed_workspace_roles_claim() {
    let mut claims = valid_claims();
    claims["https://fideslayer.com/workspace_roles"] = json!({"workspace_1": 5});

    let response = app().oneshot(verify_request(claims)).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    let id = body["workspace_ids"][0].as_str().unwrap();
    assert_eq!(body["workspace_roles"], json!({ id: "owner" }));
}
