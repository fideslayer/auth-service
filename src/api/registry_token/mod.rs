mod signing;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Serialize;
use serde_json::{json, Value};
use utoipa::ToSchema;

use crate::{api::state::AppState, auth, error::ServiceError};
use signing::{effective_registry_url, public_jwk, sign, RegistryTokenSettings, TOKEN_TTL_SECONDS};

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct RegistryTokenResponse {
    pub(crate) access_token: String,
    pub(crate) token_type: String,
    pub(crate) expires_in: u64,
    /// Registry URL the token is valid for. Equals the `aud` claim.
    pub(crate) audience: String,
    pub(crate) workspace_id: String,
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/registry-token",tag="workspaces",params(("workspace_id"=String,Path)),security(("bearer_auth"=[])),responses((status=200, description = "Registry token issued for the workspace registry", body=RegistryTokenResponse),(status=403, description = "Caller is not a member of this workspace"),(status=404, description = "Requested resource not found")))]
pub(crate) async fn issue_registry_token(
    State(s): State<AppState>,
    Path(workspace_id): Path<String>,
    h: HeaderMap,
) -> Result<Json<RegistryTokenResponse>, ServiceError> {
    auth::require_service_key(&h, &s.settings)?;
    let principal = s.authenticate(&h).await?;
    let workspace = s
        .workspace_repository
        .get_workspace(&workspace_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if workspace.archived_at.is_some() {
        return Err(ServiceError::NotFound);
    }
    let member = s
        .workspace_repository
        .get_membership(&workspace_id, &principal.user_id)
        .await?;
    if member.is_none() {
        return Err(ServiceError::Forbidden);
    }
    let settings = RegistryTokenSettings::from_env()?.ok_or_else(|| {
        ServiceError::Configuration("REGISTRY_TOKEN_SIGNING_KEY is not configured".into())
    })?;
    let audience = effective_registry_url(
        workspace.registry_url.as_deref(),
        &settings.hosted_registry_url,
    );
    let access_token = sign(&settings, &principal.user_id, &workspace_id, &audience)?;
    Ok(Json(RegistryTokenResponse {
        access_token,
        token_type: "Bearer".into(),
        expires_in: TOKEN_TTL_SECONDS,
        audience,
        workspace_id,
    }))
}

/// Public keys that registries use to verify registry tokens. Empty when no key is configured.
#[utoipa::path(get,path="/v1/registry-token/jwks.json",tag="workspaces",responses((status=200, description = "Public keys that verify registry tokens (JWK set)")))]
pub(crate) async fn registry_token_jwks() -> Result<Json<Value>, ServiceError> {
    let keys = match RegistryTokenSettings::from_env()? {
        Some(settings) => vec![public_jwk(&settings.signing_key_pem)?],
        None => Vec::new(),
    };
    Ok(Json(json!({ "keys": keys })))
}

#[cfg(test)]
mod support;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
