use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use jsonwebtoken::Algorithm;
use serde_json::json;
use tower::ServiceExt;

use super::{
    support_tests::{app, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::{token, token_with_algorithm, token_with_secret, token_without_sub},
    verify_fga_tests::{app_with_empty_workspace_memberships, app_with_workspace_memberships},
};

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
async fn verify_endpoint_provisions_and_assigns_a_default_workspace_when_the_user_has_none() {
    let (app, calls) = app_with_empty_workspace_memberships().await;
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .body(Body::empty())
        .expect("request");

    let response = app.oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    let workspace_ids = body["workspace_ids"].as_array().expect("workspace IDs");
    assert_eq!(workspace_ids.len(), 1);
    uuid::Uuid::parse_str(workspace_ids[0].as_str().expect("workspace ID"))
        .expect("workspace ID is a bare UUID");

    let calls = calls.lock().expect("calls lock");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["writes"]["tuple_keys"][0]["relation"], "owner");
    assert_eq!(
        calls[0]["writes"]["tuple_keys"][0]["user"],
        "user:61757468307c696e746567726174696f6e"
    );
}

#[tokio::test]
async fn verify_endpoint_projects_verified_principal() {
    let (app, calls) = app_with_workspace_memberships(&["workspace:776f726b73706163655f31"]).await;
    let token_value = token(valid_claims());
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {token_value}"))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({
            "user_id": "auth0|integration",
            "auth0_sub": "auth0|integration",
            "email": "integration@example.com",
            "email_verified": true,
            "workspace_ids": ["workspace_1"],
            "scopes": ["fideslayer:read"],
            "requested_capabilities": [],
            "effective_capabilities": [],
            "can_request_write": false,
            "department": null,
            "plan": null,
            "clearance": "restricted",
            "account_status": "active",
            "mfa_verified": true
        })
    );
    assert!(calls.lock().expect("calls lock").is_empty());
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
            token(json!({"exp": (chrono::Utc::now() - chrono::Duration::minutes(5)).timestamp()})),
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
