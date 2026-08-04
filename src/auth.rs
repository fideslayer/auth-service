use axum::http::{header, HeaderMap};
use jsonwebtoken::{
    decode, decode_header,
    jwk::{Jwk, JwkSet},
    DecodingKey, Validation,
};
use serde::{Deserialize, Serialize};

use crate::{error::ServiceError, settings::Settings};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuthenticatedPrincipal {
    pub user_id: String,
    pub auth0_sub: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub workspace_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct JwtClaims {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    #[serde(default, rename = "https://fideslayer.com/workspace_ids")]
    workspace_ids: Vec<String>,
}

pub fn require_service_key(headers: &HeaderMap, settings: &Settings) -> Result<(), ServiceError> {
    let provided = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok())
        .ok_or(ServiceError::Unauthorized)?;
    if provided != settings.service_api_key {
        return Err(ServiceError::Unauthorized);
    }
    Ok(())
}

pub async fn verify_bearer(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &Settings,
) -> Result<AuthenticatedPrincipal, ServiceError> {
    let token = bearer_token(headers)?;
    let algorithm = settings.algorithm()?;
    let token_header = decode_header(token).map_err(|_| ServiceError::Unauthorized)?;
    if token_header.alg != algorithm {
        return Err(ServiceError::Unauthorized);
    }
    let kid = token_header.kid.ok_or(ServiceError::Unauthorized)?;
    let jwks = load_jwks(client, settings).await?;
    let jwk = jwk_by_key_id(&jwks, &kid).ok_or(ServiceError::Unauthorized)?;
    let key = DecodingKey::from_jwk(jwk).map_err(|_| ServiceError::Unauthorized)?;
    let mut validation = Validation::new(algorithm);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.validate_nbf = true;
    validation.set_audience(&[settings.audience.as_str()]);
    validation.set_issuer(&[settings.issuer.as_str()]);
    let data =
        decode::<JwtClaims>(token, &key, &validation).map_err(|_| ServiceError::Unauthorized)?;
    Ok(AuthenticatedPrincipal {
        user_id: data.claims.sub.clone(),
        auth0_sub: data.claims.sub,
        email: data.claims.email,
        email_verified: data.claims.email_verified,
        workspace_ids: data.claims.workspace_ids,
    })
}

fn bearer_token(headers: &HeaderMap) -> Result<&str, ServiceError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .and_then(|header_value| header_value.to_str().ok())
        .map(str::trim)
        .ok_or(ServiceError::Unauthorized)?;
    value
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or(ServiceError::Unauthorized)
}

async fn load_jwks(client: &reqwest::Client, settings: &Settings) -> Result<JwkSet, ServiceError> {
    if let Some(jwks_json) = settings
        .jwks_json
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        return serde_json::from_str(jwks_json).map_err(ServiceError::from);
    }
    if settings.jwks_url.trim().is_empty() {
        return Err(ServiceError::Configuration(
            "AUTH0_JWKS_URL is required".to_string(),
        ));
    }
    client
        .get(&settings.jwks_url)
        .send()
        .await?
        .error_for_status()?
        .json::<JwkSet>()
        .await
        .map_err(ServiceError::from)
}

fn jwk_by_key_id<'jwks>(jwks: &'jwks JwkSet, kid: &str) -> Option<&'jwks Jwk> {
    jwks.keys
        .iter()
        .find(|jwk| jwk.common.key_id.as_deref() == Some(kid))
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod auth_tests;
