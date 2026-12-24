//! Internal workspace action decisions for already verified subjects.
//!
//! `POST /v1/service/workspace-actions/check` requires the internal service key;
//! never expose it to browser or MCP clients. This is not external bearer
//! verification: Registry first verifies the Gateway key and HMAC assertion.
//! Subject IDs are Auth Service verification `user_id` values, not remapped IDs.
//! Current persisted membership and permissions decide authorization: missing or
//! archived workspaces and absent memberships deny, and a custom member follows
//! its grant rows. No caller role, scope or allow decision is trusted. Browser
//! `/v1/authorize` uses the same decision with its request resource.

use crate::{
    api::json_body::JsonBody,
    api::state::AppState,
    auth,
    authorization::{workspace_action_allowed, WorkspaceAction},
    error::ServiceError,
};
use axum::{extract::State, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
/// Requests a workspace action decision for a subject a trusted internal caller has
/// already cryptographically verified (no bearer token is available to forward).
pub(crate) struct CheckWorkspaceActionRequest {
    /// Subject identifier verified by the calling service, not by this request.
    pub(crate) subject_id: String,
    /// Workspace the action targets.
    pub(crate) workspace_id: String,
    /// Workspace-scoped action being authorized.
    pub(crate) action: WorkspaceAction,
}

#[derive(Debug, Serialize, ToSchema)]
/// Defines the outcome of a service-authenticated workspace action check.
pub(crate) struct WorkspaceActionDecision {
    /// Whether the subject's membership grants the requested action.
    pub(crate) allow: bool,
}

/// Confirms a workspace action using only the persisted membership record, for callers
/// that authenticated the subject through another trusted channel (never a bearer token).
pub(super) async fn check_workspace_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<JsonBody<CheckWorkspaceActionRequest>, ServiceError>,
) -> Result<Json<WorkspaceActionDecision>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let JsonBody(request) = body?;
    let workspace = state
        .workspace_repository
        .get_workspace(&request.workspace_id)
        .await?;
    let allow = match workspace {
        Some(workspace) if workspace.archived_at.is_none() => {
            let membership = state
                .workspace_repository
                .get_membership(&request.workspace_id, &request.subject_id)
                .await?;
            match state
                .workspace_repository
                .get_member_access(&request.workspace_id, &request.subject_id)
                .await?
            {
                Some(access) => {
                    let sole_member = access.mode
                        == crate::authorization::grant_rules::PermissionsMode::Custom
                        && state
                            .workspace_repository
                            .count_memberships(&request.workspace_id)
                            .await?
                            == 1;
                    workspace_action_allowed(
                        membership.as_ref(),
                        &access,
                        sole_member,
                        request.action,
                        None,
                    )
                }
                None => false,
            }
        }
        _ => false,
    };
    Ok(Json(WorkspaceActionDecision { allow }))
}
