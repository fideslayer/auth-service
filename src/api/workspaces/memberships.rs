use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use crate::{
    api::{
        state::AppState,
        workspaces::{
            helpers::{fga, memberships, principal, require_relation},
            models::UpsertMembershipRequest,
        },
    },
    authorization::openfga,
    error::ServiceError,
    workspaces::{WorkspaceMembership, WorkspaceRole},
};

async fn prevent_last_owner_change(
    state: &AppState,
    workspace_id: &str,
    user_id: &str,
    current_role: WorkspaceRole,
) -> Result<(), ServiceError> {
    if current_role != WorkspaceRole::Owner {
        return Ok(());
    }
    let owners = memberships(state, workspace_id)
        .await?
        .into_iter()
        .filter(|membership| membership.role == WorkspaceRole::Owner)
        .collect::<Vec<_>>();
    if owners
        .iter()
        .any(|membership| membership.user_id == user_id)
        && owners.len() <= 1
    {
        return Err(ServiceError::Conflict(
            "a workspace must retain at least one owner".into(),
        ));
    }
    Ok(())
}

pub(crate) async fn list_memberships(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<WorkspaceMembership>>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    require_relation(&state, &principal.user_id, &workspace_id, "manage_access").await?;
    Ok(Json(memberships(&state, &workspace_id).await?))
}

pub(crate) async fn create_membership(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpsertMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    require_relation(&state, &principal.user_id, &workspace_id, "manage_access").await?;
    if request.user_id.trim().is_empty() {
        return Err(ServiceError::BadRequest(
            "membership user_id is required".into(),
        ));
    }

    let (api_url, store_id, model_id) = fga(&state)?;
    openfga::write_workspace_relation(
        &state.client,
        api_url,
        store_id,
        model_id,
        &request.user_id,
        request.role.as_str(),
        &workspace_id,
    )
    .await?;
    Ok(Json(WorkspaceMembership {
        workspace_id,
        user_id: request.user_id,
        role: request.role,
    }))
}

pub(crate) async fn update_membership(
    State(state): State<AppState>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<UpsertMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    require_relation(&state, &principal.user_id, &workspace_id, "manage_access").await?;
    let current = memberships(&state, &workspace_id)
        .await?
        .into_iter()
        .find(|membership| membership.user_id == user_id)
        .ok_or(ServiceError::NotFound)?;
    if current.role != request.role {
        prevent_last_owner_change(&state, &workspace_id, &user_id, current.role).await?;
        let (api_url, store_id, model_id) = fga(&state)?;
        openfga::replace_workspace_relation(
            &state.client,
            api_url,
            store_id,
            model_id,
            &user_id,
            (current.role.as_str(), request.role.as_str()),
            &workspace_id,
        )
        .await?;
    }
    Ok(Json(WorkspaceMembership {
        workspace_id,
        user_id,
        role: request.role,
    }))
}

pub(crate) async fn delete_membership(
    State(state): State<AppState>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    require_relation(&state, &principal.user_id, &workspace_id, "manage_access").await?;
    let current = memberships(&state, &workspace_id)
        .await?
        .into_iter()
        .find(|membership| membership.user_id == user_id)
        .ok_or(ServiceError::NotFound)?;
    prevent_last_owner_change(&state, &workspace_id, &user_id, current.role).await?;
    let (api_url, store_id, model_id) = fga(&state)?;
    openfga::delete_workspace_relation(
        &state.client,
        api_url,
        store_id,
        model_id,
        &user_id,
        current.role.as_str(),
        &workspace_id,
    )
    .await?;
    Ok(Json(current))
}
