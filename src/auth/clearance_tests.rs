use axum::http::HeaderMap;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;
use std::time::Duration as StdDuration;

use super::{verify_bearer, Clearance, JwksCache};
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
        audiences: vec![AUDIENCE.to_string()],
        jwks_url: "https://fideslayer-test.auth0.com/.well-known/jwks.json".to_string(),
        jwks_json: Some(json!({"keys": [{"kty": "oct", "kid": KID, "alg": "HS256", "k": "ZmlkZXNsYXllci10ZXN0LXNlY3JldC13aXRoLWVub3VnaC1lbnRyb3B5"}]}).to_string()),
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

fn headers(clearance: &str) -> HeaderMap {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let token = encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/clearance": clearance,
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt");
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    headers
}

#[tokio::test]
async fn supported_clearance_claims_are_projected_during_token_verification() {
    for (claim, expected) in [
        ("public", Clearance::Public),
        ("internal", Clearance::Internal),
        ("confidential", Clearance::Confidential),
        ("restricted", Clearance::Restricted),
    ] {
        let principal = verify_bearer(
            &headers(claim),
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await
        .expect("verified token");

        assert_eq!(principal.clearance, Some(expected), "{claim} clearance");
    }
}

#[tokio::test]
async fn unknown_clearance_claim_is_rejected_during_token_verification() {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let token = encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/clearance": "top_secret"
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt");
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());

    assert!(matches!(
        verify_bearer(
            &headers,
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn non_string_clearance_claim_is_rejected_during_token_verification() {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let token = encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/clearance": true
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt");
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());

    assert!(matches!(
        verify_bearer(
            &headers,
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await,
        Err(ServiceError::Unauthorized)
    ));
}
