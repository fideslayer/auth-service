//! Owner routes that write the grant rows of a workspace. They are the write path
//! of the person, agent and key rules that `/v1/authorize` enforces.

mod models;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_support;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};

use crate::{
    api::state::AppState, authorization::stored_grant::NewGrant, error::ServiceError,
    workspaces::WorkspaceRole,
};
use models::principal_id;
pub(crate) use models::{GrantListResponse, GrantRequest, GrantResponse};

/// The caller must be an owner of the active workspace. Returns the owner's user id.
async fn owner(s: &AppState, h: &HeaderMap, workspace_id: &str) -> Result<String, ServiceError> {
    let principal = s.authenticate(h).await?;
    let workspace = s
        .workspace_repository
        .get_workspace(workspace_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if workspace.archived_at.is_some() {
        return Err(ServiceError::NotFound);
    }
    let membership = s
        .workspace_repository
        .get_membership(workspace_id, &principal.user_id)
        .await?;
    match membership {
        Some(m) if m.role == WorkspaceRole::Owner => Ok(principal.user_id),
        _ => Err(ServiceError::Forbidden),
    }
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}/grants",tag="workspaces",params(("workspace_id"=String,Path)),security(("bearer_auth"=[])),responses((status=200, description = "Grant rows of the workspace", body=GrantListResponse),(status=403, description = "Caller is not an owner of this workspace"),(status=404, description = "Requested resource not found")))]
pub(crate) async fn list_grants(
    State(s): State<AppState>,
    Path(workspace_id): Path<String>,
    h: HeaderMap,
) -> Result<Json<GrantListResponse>, ServiceError> {
    owner(&s, &h, &workspace_id).await?;
    let grants = s.workspace_repository.list_grants(&workspace_id).await?;
    Ok(Json(GrantListResponse {
        grants: grants.into_iter().map(Into::into).collect(),
    }))
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/grants",tag="workspaces",params(("workspace_id"=String,Path)),request_body=GrantRequest,security(("bearer_auth"=[])),responses((status=201, description = "Grant row created", body=GrantResponse),(status=400, description = "Invalid grant"),(status=403, description = "Caller is not an owner of this workspace"),(status=404, description = "Workspace or member not found"),(status=409, description = "Duplicate row, or the agent is not in custom mode")))]
pub(crate) async fn create_grant(
    State(s): State<AppState>,
    Path(workspace_id): Path<String>,
    h: HeaderMap,
    Json(request): Json<GrantRequest>,
) -> Result<(StatusCode, Json<GrantResponse>), ServiceError> {
    let created_by = owner(&s, &h, &workspace_id).await?;
    let new = NewGrant {
        kind: request.kind()?,
        principal_id: principal_id(&request.principal_id)?,
        grant: request.grant()?,
        created_by,
    };
    let stored = s.workspace_repository.add_grant(&workspace_id, new).await?;
    Ok((StatusCode::CREATED, Json(stored.into())))
}

#[utoipa::path(delete,path="/v1/workspaces/{workspace_id}/grants/{grant_id}",tag="workspaces",params(("workspace_id"=String,Path),("grant_id"=String,Path)),security(("bearer_auth"=[])),responses((status=204, description = "Grant row removed"),(status=403, description = "Caller is not an owner of this workspace"),(status=404, description = "Requested resource not found")))]
pub(crate) async fn delete_grant(
    State(s): State<AppState>,
    Path((workspace_id, grant_id)): Path<(String, String)>,
    h: HeaderMap,
) -> Result<StatusCode, ServiceError> {
    owner(&s, &h, &workspace_id).await?;
    if s.workspace_repository
        .delete_grant(&workspace_id, &grant_id)
        .await?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ServiceError::NotFound)
    }
}
