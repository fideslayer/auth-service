use axum::http::HeaderMap;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;
use std::time::Duration as StdDuration;

use super::{verify_bearer, JwksCache};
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
        github_oidc: crate::config::GithubOidcSettings::default(),
        invite_email: crate::config::InviteEmailSettings::default(),
        web_cors_allowed_origins: Vec::new(),
        jwks_cache_ttl: StdDuration::from_secs(300),
        jwks_request_timeout: StdDuration::from_secs(5),
        additional_issuers: Vec::new(),
    }
}

fn headers_with_string_mfa_claim() -> HeaderMap {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let token = encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/mfa_verified": "true"
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt");
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    headers
}

#[tokio::test]
async fn non_boolean_mfa_verified_claim_is_rejected_during_token_verification() {
    assert!(matches!(
        verify_bearer(
            &headers_with_string_mfa_claim(),
            &reqwest::Client::new(),
            &settings(),
            &JwksCache::default(),
        )
        .await,
        Err(ServiceError::Unauthorized)
    ));
}
