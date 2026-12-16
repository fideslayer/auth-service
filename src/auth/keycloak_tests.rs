//! Keycloak-shaped tokens: ES256, an issuer without a trailing slash, no custom claims.
use axum::http::HeaderMap;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};

use super::tests::settings;
use super::{verify_bearer, AuthenticatedPrincipal, CredentialType, JwksCache};
use crate::{config::Settings, error::ServiceError};

pub(super) const ISSUER: &str = "http://keycloak:8080/realms/fideslayer";
const KID: &str = "kc-es256";
const KEY_PEM: &[u8] = include_bytes!("es256_test_key.pem");

pub(super) fn keycloak_settings() -> Settings {
    Settings {
        issuer: ISSUER.to_string(),
        audiences: vec!["fideslayer-api".to_string()],
        algorithm: "ES256".to_string(),
        jwks_json: Some(
            json!({"keys": [{"kty": "EC", "crv": "P-256", "kid": KID, "alg": "ES256", "use": "sig",
                "x": "nGvDTW0tQ4MOKWfLMKitzCvvGBXiokuSPqjnDZIr24E",
                "y": "7HrUhic_jshIJLG8nepu4J0Rn-FS_soDDyGBDvd4rTs"}]})
            .to_string(),
        ),
        ..settings()
    }
}

/// Signs `extra` merged over the claims every Keycloak access token carries.
pub(super) fn keycloak_token(extra: Value) -> String {
    let mut claims = json!({
        "iss": ISSUER, "aud": "fideslayer-api", "sub": "kc-user-1",
        "exp": jiff::Timestamp::now().as_second() + 300, "azp": "fideslayer-web",
    });
    claims
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let mut header = Header::new(Algorithm::ES256);
    header.kid = Some(KID.to_string());
    encode(
        &header,
        &claims,
        &EncodingKey::from_ec_pem(KEY_PEM).unwrap(),
    )
    .unwrap()
}

pub(super) async fn verify(
    settings: &Settings,
    token: &str,
) -> Result<AuthenticatedPrincipal, ServiceError> {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    verify_bearer(
        &headers,
        &reqwest::Client::new(),
        settings,
        &JwksCache::default(),
    )
    .await
}

#[tokio::test]
async fn es256_token_with_slashless_issuer_and_no_custom_claims_verifies() {
    let principal = verify(&keycloak_settings(), &keycloak_token(json!({})))
        .await
        .unwrap();

    assert_eq!(principal.user_id, "kc-user-1");
}

#[tokio::test]
async fn token_with_a_trailing_slash_on_the_issuer_also_verifies() {
    let token = keycloak_token(json!({"iss": format!("{ISSUER}/")}));

    assert!(verify(&keycloak_settings(), &token).await.is_ok());
}

#[tokio::test]
async fn rs256_configured_service_rejects_an_es256_token() {
    let settings = Settings {
        algorithm: "RS256".to_string(),
        ..keycloak_settings()
    };

    assert!(verify(&settings, &keycloak_token(json!({}))).await.is_err());
}

const SERVICE_ACCOUNT: &str = "service-account-ci-bot";

#[tokio::test]
async fn keycloak_client_credentials_token_is_an_api_token() {
    let token = keycloak_token(json!({
        "azp": "ci-bot", "client_id": "ci-bot", "preferred_username": SERVICE_ACCOUNT,
    }));

    let principal = verify(&keycloak_settings(), &token).await.unwrap();

    assert_eq!(principal.credential_type, Some(CredentialType::ApiToken));
    assert_eq!(principal.client_id.as_deref(), Some("ci-bot"));
}

#[tokio::test]
async fn service_account_sub_without_gty_is_an_api_token() {
    let token = keycloak_token(json!({"sub": SERVICE_ACCOUNT, "client_id": "ci-bot"}));

    let principal = verify(&keycloak_settings(), &token).await.unwrap();

    assert_eq!(principal.credential_type, Some(CredentialType::ApiToken));
}

#[tokio::test]
async fn keycloak_user_token_is_not_an_api_token_and_web_client_is_a_session() {
    let mut settings = keycloak_settings();
    settings.web_client_id = Some("fideslayer-web".to_string());

    let principal = verify(&settings, &keycloak_token(json!({}))).await.unwrap();

    assert_eq!(principal.credential_type, Some(CredentialType::Session));
    let other = keycloak_token(json!({"azp": "other-app"}));
    assert_eq!(
        verify(&settings, &other).await.unwrap().credential_type,
        None
    );
}

#[tokio::test]
async fn a_service_account_name_without_a_client_id_claim_is_not_an_api_token() {
    let token = keycloak_token(json!({"preferred_username": SERVICE_ACCOUNT}));

    let principal = verify(&keycloak_settings(), &token).await.unwrap();

    assert_eq!(principal.credential_type, None);
}
