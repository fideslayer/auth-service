use super::tests::{jwt, jwt_with_issuer, settings, AUDIENCE, KID};
use crate::{config::Settings, error::ServiceError};
use axum::http::HeaderMap;

use super::{verify_bearer, JwksCache};

const ADDITIONAL_ISSUER: &str = "https://auth.fideslayer.com/";

async fn verify_token(settings: &Settings, token: &str) -> Result<(), ServiceError> {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", format!("Bearer {token}").parse().unwrap());
    verify_bearer(
        &headers,
        &reqwest::Client::new(),
        settings,
        &JwksCache::default(),
    )
    .await
    .map(|_| ())
}

#[tokio::test]
async fn canonical_issuer_token_passes_when_additional_issuers_are_configured() {
    let settings = Settings {
        additional_issuers: vec![ADDITIONAL_ISSUER.to_string()],
        ..settings()
    };

    assert!(verify_token(&settings, &jwt(AUDIENCE, 300)).await.is_ok());
}

#[tokio::test]
async fn additional_issuer_token_passes() {
    let settings = Settings {
        additional_issuers: vec![ADDITIONAL_ISSUER.to_string()],
        ..settings()
    };
    let token = jwt_with_issuer(ADDITIONAL_ISSUER, AUDIENCE, 300, KID);

    assert!(verify_token(&settings, &token).await.is_ok());
}

#[tokio::test]
async fn unlisted_issuer_token_is_rejected() {
    let settings = Settings {
        additional_issuers: vec![ADDITIONAL_ISSUER.to_string()],
        ..settings()
    };
    let token = jwt_with_issuer("https://unlisted.example/", AUDIENCE, 300, KID);

    assert!(matches!(
        verify_token(&settings, &token).await,
        Err(ServiceError::Unauthorized)
    ));
}
