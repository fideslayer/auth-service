use std::collections::BTreeMap;

use axum::http::{header, HeaderMap};
use jsonwebtoken::{decode, decode_header, Validation};
use serde::Deserialize;

use super::claim_parsing::{lenient_claim_string, lenient_workspace_roles};
use super::{
    client_identity::{credential_type, is_service_account, safe_client_id},
    jwks::{auth0_source, decoding_key_for_kid},
    profile_claims::non_empty,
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
    #[serde(
        default,
        rename = "https://fideslayer.com/name",
        deserialize_with = "lenient_claim_string"
    )]
    name: Option<String>,
    #[serde(
        default,
        rename = "https://fideslayer.com/client_name",
        deserialize_with = "lenient_claim_string"
    )]
    client_name: Option<String>,
    #[serde(default, deserialize_with = "lenient_claim_string")]
    azp: Option<String>,
    #[serde(default, deserialize_with = "lenient_claim_string")]
    gty: Option<String>,
    #[serde(default, deserialize_with = "lenient_claim_string")]
    client_id: Option<String>,
    #[serde(default, deserialize_with = "lenient_claim_string")]
    preferred_username: Option<String>,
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
    let token_header = decode_header(token).map_err(|_| ServiceError::rejected("bad header"))?;
    if token_header.alg != algorithm {
        return Err(ServiceError::rejected("algorithm not allowed"));
    }
    let kid = token_header
        .kid
        .ok_or_else(|| ServiceError::rejected("no key id"))?;
    let key = decoding_key_for_kid(client, &auth0_source(settings), cache, &kid).await?;
    let mut validation = Validation::new(algorithm);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.validate_nbf = true;
    validation.set_audience(&settings.audiences);
    validation.set_issuer(&settings.accepted_issuers());
    let data = decode::<JwtClaims>(token, &key, &validation).map_err(|error| {
        tracing::warn!(error = %error, "jwt verification failed");
        ServiceError::Unauthorized
    })?;
    let claims = &data.claims;
    let client_id = safe_client_id(claims.azp.as_deref().or(claims.client_id.as_deref()));
    let credential_type = credential_type(
        claims.gty.as_deref(),
        is_service_account(
            &claims.sub,
            claims.client_id.as_deref(),
            claims.preferred_username.as_deref(),
        ),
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
        name: non_empty(data.claims.name),
        client_name: non_empty(data.claims.client_name),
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
