use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::support::{
    app, block_on, jwks, post_token, set_env, signing_key_pem, verify, ENV_LOCK, HOSTED,
};
use crate::api::{
    support_tests::{response_body, valid_claims},
    tokens_tests::token,
};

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

#[test]
fn member_gets_a_registry_token_with_only_a_bearer_token() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let app = app(None);
        let mut claims = valid_claims();
        claims["sub"] = json!("auth0|member");
        // No x-auth-service-key header: a browser sends only the user's token.
        let request = Request::post("/v1/workspaces/one/registry-token")
            .header("authorization", format!("Bearer {}", token(claims)))
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response_body(response).await["workspace_id"], json!("one"));
    });
    set_env(None);
}

// Test-only key from `openssl genpkey -algorithm ed25519`: PKCS#8 v1, no embedded public key.
const OPENSSL_V1_KEY_PEM: &str = "-----BEGIN PRIVATE KEY-----
MC4CAQAwBQYDK2VwBCIEIN0lPa/wVftU+ZWNjUiQCTpGFD5JwikQPlILMdQOsGy0
-----END PRIVATE KEY-----
";
const OPENSSL_V1_PUBLIC_X: &str = "KN-PVkSzwKmQHr7K7nlK08J0RgFKDOz-x1Nrcb-b5A0";

#[test]
fn openssl_pkcs8_v1_ed25519_key_publishes_jwk_and_signs_tokens() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(OPENSSL_V1_KEY_PEM));
    block_on(async {
        let app = app(None);
        let published = jwks(&app).await;
        assert_eq!(published["keys"][0]["x"], json!(OPENSSL_V1_PUBLIC_X));
        let response = post_token(&app, "auth0|member").await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_body(response).await;
        let claims = verify(body["access_token"].as_str().unwrap(), &published, HOSTED);
        assert_eq!(claims["sub"], json!("auth0|member"));
    });
    set_env(None);
}
