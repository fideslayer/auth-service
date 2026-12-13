//! Service-only lookup of a user's active workspace roles for the Auth0 post-login Action.
//!
//! `user_id` is the Auth0 `sub`, which is also the membership `user_id` used by verify.

use std::collections::BTreeMap;

use axum::{body::Bytes, extract::State, http::HeaderMap, Json};
use axum::{
    extract::{FromRequestParts, State},
    http::request::Parts,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::state::AppState;
use crate::{auth, error::ServiceError};

/// Checks the service key before the body extractor runs, so a bad body without a key gets 401.
pub(crate) struct RequireServiceKey;

impl FromRequestParts<AppState> for RequireServiceKey {
    type Rejection = ServiceError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        auth::require_service_key(&parts.headers, &state.settings)?;
        Ok(Self)
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct WorkspaceRolesRequest {
    /// Auth0 subject of the user whose workspace roles are requested.
    pub(crate) user_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct WorkspaceRolesResponse {
    /// Active workspace roles keyed by workspace id (`owner` or `member`).
    pub(crate) workspace_roles: BTreeMap<String, String>,
}

#[utoipa::path(
    post,
    path = "/v1/workspace-roles",
    tag = "auth",
    request_body = WorkspaceRolesRequest,
    security(("service_key" = [])),
    responses(
        (status = 200, description = "Active workspace roles for the user", body = WorkspaceRolesResponse),
        (status = 401, description = "Missing or invalid service key")
    )
)]
pub(crate) async fn list_workspace_roles(
    _key: RequireServiceKey,
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<WorkspaceRolesResponse>, ServiceError> {
    // Parse the body only after the key check, so a request without a key always gets 401.
    auth::require_service_key(&headers, &state.settings)?;
    let request: WorkspaceRolesRequest = serde_json::from_slice(&body)
        .map_err(|error| ServiceError::BadRequest(error.to_string()))?;
    Json(request): Json<WorkspaceRolesRequest>,
) -> Result<Json<WorkspaceRolesResponse>, ServiceError> {
    let repository = &state.workspace_repository;
    let mut workspace_roles = BTreeMap::new();
    for workspace in repository.list_user_workspaces(&request.user_id).await? {
        if let Some(membership) = repository
            .get_membership(&workspace.id, &request.user_id)
            .await?
        {
            workspace_roles.insert(workspace.id, membership.role.as_str().to_string());
        }
    }
    Ok(Json(WorkspaceRolesResponse { workspace_roles }))
}
