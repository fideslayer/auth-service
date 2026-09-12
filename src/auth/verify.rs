use axum::http::{header, HeaderMap};
use jsonwebtoken::{decode, decode_header, DecodingKey, Validation};
use serde::Deserialize;
use subtle::ConstantTimeEq;

use super::{
    jwks::jwk_by_key_id, jwks::load_jwks, AccountStatus, AuthenticatedPrincipal, Clearance,
    JwksCache,
};
use crate::{config::Settings, error::ServiceError};

#[derive(Debug, Deserialize)]
struct JwtClaims {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    #[serde(default)]
    scope: String,
    #[serde(default, rename = "https://fideslayer.com/workspace_ids")]
    workspace_ids: Vec<String>,
    #[serde(default, rename = "https://fideslayer.com/department")]
    department: Option<String>,
    #[serde(default, rename = "https://fideslayer.com/plan")]
    plan: Option<String>,
    #[serde(default, rename = "https://fideslayer.com/clearance")]
    clearance: Option<Clearance>,
    #[serde(default, rename = "https://fideslayer.com/account_status")]
    account_status: AccountStatus,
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
    let token = bearer_token(headers).inspect_err(|_| {
        tracing::warn!(
            authorization_header_present = headers.contains_key(header::AUTHORIZATION),
            "bearer token missing or malformed"
        );
    })?;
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
    validation.set_audience(&settings.audiences);
    validation.set_issuer(&[settings.issuer.as_str()]);
    let data = decode::<JwtClaims>(token, &key, &validation).map_err(|error| {
        tracing::warn!(error = %error, "jwt verification failed");
        ServiceError::Unauthorized
    })?;
    Ok(AuthenticatedPrincipal {
        user_id: data.claims.sub.clone(),
        auth0_sub: data.claims.sub,
        email: data.claims.email,
        email_verified: data.claims.email_verified,
        workspace_ids: data.claims.workspace_ids,
        scopes: data
            .claims
            .scope
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
        requested_capabilities: Vec::new(),
        effective_capabilities: Vec::new(),
        can_request_write: false,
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
mod tests {
    use axum::http::HeaderMap;

    use super::bearer_token;

    #[test]
    fn bearer_token_trims_surrounding_header_whitespace() {
        let mut headers = HeaderMap::new();
        headers.insert("authorization", " \tBearer token\t ".parse().unwrap());

        assert_eq!(bearer_token(&headers).expect("bearer token"), "token");
    }

    #[test]
    fn bearer_token_rejects_whitespace_only_token() {
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer \t ".parse().unwrap());

        assert!(bearer_token(&headers).is_err());
    }
}
