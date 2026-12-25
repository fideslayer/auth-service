use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;
use std::time::Duration as StdDuration;

use super::*;
use crate::{config::Settings, error::ServiceError};
use axum::http::HeaderMap;

const ISSUER: &str = "https://fideslayer-test.auth0.com/";
pub(super) const AUDIENCE: &str = "fideslayer-api";
pub(super) const KID: &str = "fideslayer-test-key";
const SECRET: &[u8] = b"fideslayer-test-secret-with-enough-entropy";

pub(super) fn settings() -> Settings {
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
    }
}

pub(super) fn jwt(audience: &str, lifetime: i64) -> String {
    jwt_with_kid(audience, lifetime, KID)
}

fn jwt_with_kid(audience: &str, lifetime: i64, kid: &str) -> String {
    jwt_with_issuer(ISSUER, audience, lifetime, kid)
}

pub(super) fn jwt_with_issuer(issuer: &str, audience: &str, lifetime: i64, kid: &str) -> String {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(kid.to_string());
    encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": audience,
            "iss": issuer,
            "exp": jiff::Timestamp::now().as_second() + lifetime,
            "email": "ofek@example.com",
            "email_verified": true,
            "https://fideslayer.com/workspace_ids": ["workspace-main"]
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt")
}

#[tokio::test]
async fn verified_token_projects_principal() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {}", jwt(AUDIENCE, 300)).parse().unwrap(),
    );
    let principal = verify_bearer(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .expect("verified token");
    assert_eq!(principal.user_id, "auth0|ofek");
    assert_eq!(principal.email.as_deref(), Some("ofek@example.com"));
    assert_eq!(principal.workspace_ids, vec!["workspace-main"]);
}

#[tokio::test]
async fn verified_token_defaults_omitted_optional_claims() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {}", jwt(AUDIENCE, 300)).parse().unwrap(),
    );
    let principal = verify_bearer(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .expect("verified token");

    assert!(principal.scopes.is_empty());
    assert!(!principal.mfa_verified);
    assert!(principal.department.is_none());
    assert!(principal.plan.is_none());
    assert!(principal.clearance.is_none());
    assert_eq!(principal.account_status, AccountStatus::Active);
}

#[tokio::test]
async fn configured_mcp_audience_is_accepted() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {}", jwt("fideslayer-mcp", 300))
            .parse()
            .unwrap(),
    );
    assert!(verify_bearer(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .is_ok());
}

#[tokio::test]
async fn tokens_with_unknown_key_id_or_wrong_audience_are_rejected() {
    for token in [
        jwt_with_kid(AUDIENCE, 300, "unknown-key-id"),
        jwt("wrong-api", 300),
    ] {
        let mut headers = HeaderMap::new();
        headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
        assert!(matches!(
            verify_bearer(
                &headers,
                &reqwest::Client::new(),
                &settings(),
                &JwksCache::default()
            )
            .await,
            // A refusal we can name carries the reason the log needs; a wrong audience does not.
            Err(ServiceError::Unauthorized) | Err(ServiceError::TokenRejected(_))
        ));
    }
}
