mod jwks;

use axum::http::{header, HeaderMap};
use jsonwebtoken::{decode, decode_header, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use utoipa::ToSchema;

use crate::{config::Settings, error::ServiceError};
pub(crate) use jwks::JwksCache;
use jwks::{jwk_by_key_id, load_jwks};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AuthenticatedPrincipal {
    pub user_id: String,
    pub auth0_sub: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub workspace_ids: Vec<String>,
    pub department: Option<String>,
    pub plan: Option<String>,
    pub clearance: Option<String>,
    pub account_status: Option<String>,
    pub mfa_verified: bool,
}

#[derive(Debug, Deserialize)]
struct JwtClaims {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    #[serde(default, rename = "https://fideslayer.com/workspace_ids")]
    workspace_ids: Vec<String>,
    #[serde(default, rename = "https://fideslayer.com/department")]
    department: Option<String>,
    #[serde(default, rename = "https://fideslayer.com/plan")]
    plan: Option<String>,
    #[serde(default, rename = "https://fideslayer.com/clearance")]
    clearance: Option<String>,
    #[serde(default, rename = "https://fideslayer.com/account_status")]
    account_status: Option<String>,
    #[serde(default, rename = "https://fideslayer.com/mfa_verified")]
    mfa_verified: bool,
}

pub fn require_service_key(headers: &HeaderMap, settings: &Settings) -> Result<(), ServiceError> {
    let provided = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok())
        .ok_or(ServiceError::Unauthorized)?;
    if !bool::from(
        provided
            .as_bytes()
            .ct_eq(settings.service_api_key.as_bytes()),
    ) {
        return Err(ServiceError::Unauthorized);
    }
    Ok(())
}

pub async fn verify_bearer(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &Settings,
    cache: &JwksCache,
) -> Result<AuthenticatedPrincipal, ServiceError> {
    let token = bearer_token(headers)?;
    let algorithm = settings.algorithm()?;
    let token_header = decode_header(token).map_err(|_| ServiceError::Unauthorized)?;
    if token_header.alg != algorithm {
        return Err(ServiceError::Unauthorized);
    }
    let kid = token_header.kid.ok_or(ServiceError::Unauthorized)?;
    let jwks = load_jwks(client, settings, cache, false).await?;
    let jwk = match jwk_by_key_id(&jwks, &kid) {
        Some(jwk) => jwk.clone(),
        None if settings.jwks_json.is_none() => {
            let refreshed = load_jwks(client, settings, cache, true).await?;
            jwk_by_key_id(&refreshed, &kid)
                .ok_or(ServiceError::Unauthorized)?
                .clone()
        }
        None => return Err(ServiceError::Unauthorized),
    };
    let key = DecodingKey::from_jwk(&jwk).map_err(|_| ServiceError::Unauthorized)?;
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
        department: data.claims.department,
        plan: data.claims.plan,
        clearance: data.claims.clearance,
        account_status: data.claims.account_status,
        mfa_verified: data.claims.mfa_verified,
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

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
