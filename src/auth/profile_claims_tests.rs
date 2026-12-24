use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;
use std::time::Duration as StdDuration;

use super::*;
use crate::config::Settings;
use axum::http::HeaderMap;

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
        additional_issuers: Vec::new(),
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
        jwks_request_timeout: StdDuration::from_secs(5),
        github_oidc: crate::config::GithubOidcSettings::default(),
        invite_email: crate::config::InviteEmailSettings::default(),
        web_cors_allowed_origins: Vec::new(),
    }
}

#[tokio::test]
async fn verified_token_projects_profile_names_and_drops_blank_ones() {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let token = encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/name": "Dana K.",
            "https://fideslayer.com/client_name": "   "
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt");
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    let principal = verify_bearer(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .expect("verified token");
    assert_eq!(principal.name.as_deref(), Some("Dana K."));
    assert_eq!(principal.client_name, None);
}

#[tokio::test]
async fn non_string_profile_claims_still_verify_as_absent() {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let token = encode(
        &header,
        &json!({
            "sub": "auth0|ofek",
            "aud": AUDIENCE,
            "iss": ISSUER,
            "exp": jiff::Timestamp::now().as_second() + 300,
            "https://fideslayer.com/name": 42,
            "https://fideslayer.com/client_name": ["not", "a", "name"]
        }),
        &EncodingKey::from_secret(SECRET).expect("test secret"),
    )
    .expect("test jwt");
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    let principal = verify_bearer(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
    .expect("verified token");
    assert_eq!(principal.name, None);
    assert_eq!(principal.client_name, None);
}
