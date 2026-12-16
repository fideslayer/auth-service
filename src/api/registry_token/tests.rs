use axum::http::StatusCode;
use serde_json::json;

use super::support::{
    app, block_on, jwks, post_token, set_env, signing_key_pem, verify, ENV_LOCK, HOSTED,
};
use crate::api::support_tests::response_body;

#[test]
fn member_token_targets_the_hosted_registry_by_default() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let app = app(None);
        let response = post_token(&app, "auth0|member").await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_body(response).await;
        assert_eq!(body["audience"], json!(HOSTED));
        assert_eq!(body["expires_in"], json!(600));
        let claims = verify(
            body["access_token"].as_str().unwrap(),
            &jwks(&app).await,
            HOSTED,
        );
        assert_eq!(claims["sub"], json!("auth0|member"));
        assert_eq!(claims["workspace_id"], json!("one"));
        assert_eq!(claims["aud"], json!(HOSTED));
        assert_eq!(
            claims["exp"].as_u64().unwrap() - claims["iat"].as_u64().unwrap(),
            600
        );
    });
}

#[test]
fn token_audience_is_the_workspace_registry_when_set() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let app = app(Some("https://registry.customer.example"));
        let response = post_token(&app, "auth0|member").await;
        let body = response_body(response).await;
        assert_eq!(body["audience"], json!("https://registry.customer.example"));
        let claims = verify(
            body["access_token"].as_str().unwrap(),
            &jwks(&app).await,
            "https://registry.customer.example",
        );
        assert_eq!(claims["workspace_id"], json!("one"));
    });
}

#[test]
fn non_member_gets_no_token() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let app = app(None);
        let response = post_token(&app, "auth0|stranger").await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn unconfigured_signing_key_issues_no_token_and_publishes_no_keys() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(None);
    block_on(async {
        let app = app(None);
        let response = post_token(&app, "auth0|member").await;
        assert_ne!(response.status(), StatusCode::OK);
        assert_eq!(jwks(&app).await, json!({ "keys": [] }));
    });
}
