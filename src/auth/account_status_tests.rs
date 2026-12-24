use axum::http::HeaderMap;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;
use std::time::Duration as StdDuration;

use super::*;
use crate::{config::Settings, error::ServiceError};

const ISSUER: &str = "https://fideslayer-test.auth0.com/";
const AUDIENCE: &str = "fideslayer-api";
const KID: &str = "fideslayer-test-key";
const SECRET: &[u8] = b"fideslayer-test-secret-with-enough-entropy";

fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: "postgres://localhost/auth-service".to_string(),
        issuer: ISSUER.to_string(),
        audiences: vec![AUDIENCE.to_string(), "fideslayer-mcp".to_string()],
        jwks_url: "https://fideslayer-test.auth0.com/.well-known/jwks.json".to_string(),
        jwks_json: Some(
            json!({"keys": [{"kty": "oct", "kid": KID, "alg": "HS256", "k": "ZmlkZXNsYXllci10ZXN0LXNlY3JldC13aXRoLWVub3VnaC1lbnRyb3B5"}]}).to_string(),
        ),
        algorithm: "HS256".to_string(),
        service_api_key: "service-test-key".to_string(),
        management_client_id: None,
        management_client_secret: None,
        management_audience: None,
        idp_user_deletion: crate::config::IdpUserDeletion::Auth0,
        web_client_id: None,
        jwks_cache_ttl: StdDuration::from_secs(300),
        additional_issuers: Vec::new(),
        jwks_request_timeout: StdDuration::from_secs(5),
        github_oidc: crate::config::GithubOidcSettings::default(),
        invite_email: crate::config::InviteEmailSettings::default(),
        web_cors_allowed_origins: Vec::new(),
    }
}

fn jwt_with_account_status(account_status: serde_json::Value) -> String {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/account_status": account_status,
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt")
}

fn headers(account_status: serde_json::Value) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {}", jwt_with_account_status(account_status))
            .parse()
            .unwrap(),
    );
    headers
}

#[tokio::test]
async fn verified_token_projects_explicit_active_account_status() {
    let principal = verify_bearer(
        &headers(json!("active")),
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .expect("verified token");

    assert_eq!(principal.account_status, AccountStatus::Active);
}

#[tokio::test]
async fn verified_token_projects_explicit_suspended_account_status() {
    let principal = verify_bearer(
        &headers(json!("suspended")),
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .expect("verified token");

    assert_eq!(principal.account_status, AccountStatus::Suspended);
}

#[tokio::test]
async fn verified_token_rejects_unknown_account_status() {
    assert!(matches!(
        verify_bearer(
            &headers(json!("pending_review")),
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn verified_token_rejects_null_account_status() {
    assert!(matches!(
        verify_bearer(
            &headers(serde_json::Value::Null),
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn verified_token_rejects_boolean_account_status() {
    assert!(matches!(
        verify_bearer(
            &headers(json!(true)),
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await,
        Err(ServiceError::Unauthorized)
    ));
}
