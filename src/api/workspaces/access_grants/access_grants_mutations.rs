use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use crate::{
    api::{
        state::AppState,
        workspaces::{
            access_grants::{
                UpsertWorkspaceAccessGrantRequest, WorkspaceAccessGrant, WorkspacePermission,
            },
            helpers::{fga, principal, require_relation},
        },
    },
    authorization::openfga,
    error::ServiceError,
};

const ASSIGNABLE_RELATIONS: [&str; 4] = ["owner", "manage_access", "edit", "view"];

pub(crate) async fn replace_access_grant(
    State(state): State<AppState>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<UpsertWorkspaceAccessGrantRequest>,
) -> Result<Json<WorkspaceAccessGrant>, ServiceError> {
    let authenticated = principal(&state, &headers).await?;
    require_relation(
        &state,
        &authenticated.user_id,
        &workspace_id,
        "manage_access",
    )
    .await?;
    validate_access_grant(&user_id, &request.permissions)?;
    let mut permissions = request.permissions;
    permissions.sort();
    permissions.dedup();
    let (api_url, store_id, model_id) = fga(&state)?;
    let writes = permissions
        .iter()
        .map(|permission| {
            (
                user_id.as_str(),
                permission.relation(),
                workspace_id.as_str(),
            )
        })
        .collect::<Vec<_>>();
    let deletes = removable_relations(&permissions, &user_id, &workspace_id);
    openfga::write_workspace_relationships(
        &state.client,
        api_url,
        store_id,
        model_id,
        &writes,
        &deletes,
    )
    .await?;
    Ok(Json(WorkspaceAccessGrant {
        workspace_id,
        user_id,
        permissions,
    }))
}

pub(crate) async fn delete_access_grant(
    State(state): State<AppState>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceAccessGrant>, ServiceError> {
    let authenticated = principal(&state, &headers).await?;
    require_relation(
        &state,
        &authenticated.user_id,
        &workspace_id,
        "manage_access",
    )
    .await?;
    if user_id == authenticated.user_id {
        return Err(ServiceError::Conflict(
            "an administrator cannot revoke their own workspace access".into(),
        ));
    }
    let (api_url, store_id, model_id) = fga(&state)?;
    let deletes = removable_relations(&[], &user_id, &workspace_id);
    openfga::write_workspace_relationships(
        &state.client,
        api_url,
        store_id,
        model_id,
        &[],
        &deletes,
    )
    .await?;
    Ok(Json(WorkspaceAccessGrant {
        workspace_id,
        user_id,
        permissions: Vec::new(),
    }))
}

fn validate_access_grant(
    user_id: &str,
    permissions: &[WorkspacePermission],
) -> Result<(), ServiceError> {
    if user_id.trim().is_empty() {
        return Err(ServiceError::BadRequest(
            "access grant user_id is required".into(),
        ));
    }
    if permissions.is_empty() {
        return Err(ServiceError::BadRequest(
            "at least one workspace permission is required".into(),
        ));
    }
    Ok(())
}

fn removable_relations<'a>(
    permissions: &[WorkspacePermission],
    user_id: &'a str,
    workspace_id: &'a str,
) -> Vec<(&'a str, &'a str, &'a str)> {
    ASSIGNABLE_RELATIONS
        .iter()
        .filter(|relation| {
            **relation != "owner"
                && !permissions
                    .iter()
                    .any(|permission| permission.relation() == **relation)
        })
        .map(|relation| (user_id, *relation, workspace_id))
        .collect()
}
