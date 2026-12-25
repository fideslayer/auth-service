pub(crate) mod signing;

use axum::{extract::State, http::HeaderMap, Json};
use serde::Serialize;
use serde_json::{json, Value};
use utoipa::ToSchema;

use crate::{
    api::{json_body::PathParam, state::AppState},
    authorization,
    error::ServiceError,
};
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
    PathParam(workspace_id): PathParam<String>,
    h: HeaderMap,
) -> Result<Json<RegistryTokenResponse>, ServiceError> {
    let principal = s.authenticate(&h).await?;
    let workspace = s
        .workspace_repository
        .get_workspace(&workspace_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if workspace.archived_at.is_some() {
        return Err(ServiceError::NotFound);
    }
    // A person keeps a token as a member. An agent or a key gets one only when its
    // rows allow viewing the workspace. The token is an identity token: the registry
    // decides each call through `/v1/authorize`, which narrows agents and keys.
    let allowed =
        authorization::resolve(&s.workspace_repository, &workspace_id, &principal.user_id)
            .await?
            .is_some_and(|accessor| accessor.can_enter());
    if !allowed {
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
#[path = "agent_key_tests.rs"]
mod agent_key_tests;
#[cfg(test)]
pub(crate) mod support;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
