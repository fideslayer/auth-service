use std::collections::BTreeMap;

use axum::http::{header, HeaderMap};
use jsonwebtoken::{decode, decode_header, Validation};
use serde::Deserialize;
use subtle::ConstantTimeEq;

use super::{
    client_identity::{credential_type, safe_client_id},
    jwks::{auth0_source, decoding_key_for_kid},
    AccountStatus, AuthenticatedPrincipal, Clearance, JwksCache,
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
    #[serde(
        default,
        rename = "https://fideslayer.com/workspace_roles",
        deserialize_with = "lenient_workspace_roles"
    )]
    workspace_roles: BTreeMap<String, String>,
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
    #[serde(default, deserialize_with = "lenient_claim_string")]
    azp: Option<String>,
    #[serde(default, deserialize_with = "lenient_claim_string")]
    gty: Option<String>,
}

/// A non-string azp or gty claim becomes absent, so the token still decodes.
fn lenient_claim_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(value) => Ok(Some(value)),
        serde_json::Value::Null => Ok(None),
        other => {
            tracing::warn!(claim_type = ?other, "non-string azp/gty claim ignored");
            Ok(None)
        }
    }
}

/// A malformed roles claim becomes empty, so the token still decodes.
fn lenient_workspace_roles<'de, D>(deserializer: D) -> Result<BTreeMap<String, String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let claim = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(claim).unwrap_or_else(|_| {
        tracing::warn!("malformed workspace_roles claim ignored");
        BTreeMap::new()
    }))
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
    let key = decoding_key_for_kid(client, &auth0_source(settings), cache, &kid).await?;
    let mut validation = Validation::new(algorithm);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.validate_nbf = true;
    validation.set_audience(&settings.audiences);
    let issuers: Vec<&str> = std::iter::once(settings.issuer.as_str())
        .chain(settings.additional_issuers.iter().map(String::as_str))
        .collect();
    validation.set_issuer(&issuers);
    let data = decode::<JwtClaims>(token, &key, &validation).map_err(|error| {
        tracing::warn!(error = %error, "jwt verification failed");
        ServiceError::Unauthorized
    })?;
    let client_id = safe_client_id(data.claims.azp.as_deref());
    let credential_type = credential_type(
        data.claims.gty.as_deref(),
        client_id.as_deref(),
        settings.web_client_id.as_deref(),
    );
    Ok(AuthenticatedPrincipal {
        client_id,
        credential_type,
        user_id: data.claims.sub.clone(),
        auth0_sub: data.claims.sub,
        email: data.claims.email,
        email_verified: data.claims.email_verified,
        workspace_ids: data.claims.workspace_ids,
        // Read and UI only: shared-list writes re-check the role in the database via /v1/workspace-roles.
        workspace_roles: data.claims.workspace_roles,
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

pub(super) fn bearer_token(headers: &HeaderMap) -> Result<&str, ServiceError> {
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
#[path = "verify_tests.rs"]
mod tests;
