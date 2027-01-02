use axum::http::HeaderMap;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};

use super::{verify_github_actions_token, JwksCache};
use crate::{
    config::{GithubOidcSettings, Settings},
    error::ServiceError,
};

pub(crate) const ISSUER: &str = "https://token.actions.githubusercontent.com";
pub(crate) const AUDIENCE: &str = "https://registry.fideslayer.com";
pub(super) const KID: &str = "github-oidc-test-key";
const PRIVATE_KEY_PEM: &[u8] = include_bytes!("github_oidc_test_key.pem");
const MODULUS: &str = "v0MGGTguxui_aYT6dohuXb6wTbXbvx_pW_Ihxg0xmlMT1BrOD45Bc2BSplzVy19RoLnw9mCu72HHXa9WUj6e6QKgI8-Pc6gimjV3_7FXfKBUVeSJDpXO-6N5sdsoviyKYDxFGjRogllX582g23AG13Qp0TZsk_vyI8qDiAkl-y8dhFSy02ZGbSkH9AIyQRszuzTCdI15qa1olhs-6vsGzx6eEfiBwBkVNuPtvxHy88Mb_bgHJH9F0r0DjpPg-hW-aEd8w9GzmHOFZ8gEcZp9r2JwCnXKlVT1czprsoqIcmEFSTG3i7ZgzN0aSborLS2O_xOE-2n8B39IBzxiV5JukQ";

pub(crate) fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: "postgres://localhost/auth-service".to_string(),
        issuer: "https://auth0.example/".to_string(),
        audiences: vec!["audience".to_string()],
        jwks_url: "https://auth0.example/.well-known/jwks.json".to_string(),
        jwks_json: Some("{\"keys\":[]}".to_string()),
        algorithm: "RS256".to_string(),
        service_api_key: "service-test-key".to_string(),
        management_client_id: None,
        management_client_secret: None,
        management_audience: None,
        idp_user_deletion: crate::config::IdpUserDeletion::Auth0,
        web_client_id: None,
        jwks_cache_ttl: std::time::Duration::from_secs(300),
        additional_issuers: Vec::new(),
        jwks_request_timeout: std::time::Duration::from_secs(5),
        github_oidc: GithubOidcSettings {
            enabled: true,
            issuer: ISSUER.to_string(),
            audience: AUDIENCE.to_string(),
            jwks_url: "https://github.example/.well-known/jwks".to_string(),
            jwks_json: Some(
                json!({"keys": [{"kty": "RSA", "kid": KID, "alg": "RS256", "use": "sig", "n": MODULUS, "e": "AQAB"}]})
                    .to_string(),
            ),
        },
        invite_email: crate::config::InviteEmailSettings::default(),
        web_cors_allowed_origins: Vec::new(),
    }
}

pub(crate) fn claims() -> Value {
    json!({
        "iss": ISSUER,
        "aud": AUDIENCE,
        "sub": "repo:fideslayer/auth-service:pull_request",
        "exp": jiff::Timestamp::now().as_second() + 300,
        "nbf": jiff::Timestamp::now().as_second() - 10,
        "repository": "fideslayer/auth-service",
        "repository_id": "1001",
        "repository_owner": "fideslayer",
        "repository_owner_id": "2002",
        "sha": "0123456789abcdef0123456789abcdef01234567",
        "ref": "refs/pull/7/merge",
        "event_name": "pull_request",
        "workflow_ref": "fideslayer/auth-service/.github/workflows/gate.yml@refs/pull/7/merge",
        "run_id": "3003"
    })
}

pub(crate) fn sign(claims: &Value) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(KID.to_string());
    sign_with(&header, claims)
}

pub(super) fn sign_with(header: &Header, claims: &Value) -> String {
    let key = EncodingKey::from_rsa_pem(PRIVATE_KEY_PEM).expect("test key");
    encode(header, claims, &key).expect("test jwt")
}

pub(super) async fn verify(token: &str) -> Result<super::GithubActionsClaims, ServiceError> {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    verify_github_actions_token(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await
}

pub(super) async fn assert_rejected(change: impl FnOnce(&mut Value)) {
    let mut claims = claims();
    change(&mut claims);
    let result = verify(&sign(&claims)).await;
    assert!(matches!(result, Err(ServiceError::Unauthorized)));
}

#[tokio::test]
async fn valid_github_token_returns_run_claims() {
    let claims = verify(&sign(&claims())).await.expect("verified token");

    assert_eq!(claims.repository, "fideslayer/auth-service");
    assert_eq!(claims.repository_id, "1001");
    assert_eq!(claims.repository_owner_id, "2002");
    assert_eq!(claims.git_ref, "refs/pull/7/merge");
    assert_eq!(claims.event_name, "pull_request");
    assert_eq!(claims.run_id, "3003");
}

#[tokio::test]
async fn wrong_audience_is_rejected() {
    assert_rejected(|c| c["aud"] = json!("https://other.example")).await;
}

#[tokio::test]
async fn wrong_issuer_is_rejected() {
    assert_rejected(|c| c["iss"] = json!("https://evil.example")).await;
}

#[tokio::test]
async fn expired_token_is_rejected() {
    let expired = jiff::Timestamp::now().as_second() - 600;
    assert_rejected(|c| c["exp"] = json!(expired)).await;
}

#[tokio::test]
async fn token_missing_repository_id_is_rejected() {
    assert_rejected(|c| {
        c.as_object_mut()
            .expect("claims object")
            .remove("repository_id");
    })
    .await;
}
