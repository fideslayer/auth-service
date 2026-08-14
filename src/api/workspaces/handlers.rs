use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use tracing::error;

use crate::{
    api::{
        state::AppState,
        workspaces::{
            helpers::{fga, name, principal, require_relation},
            models::{CreateWorkspaceRequest, UpdateWorkspaceRequest},
        },
    },
    authorization::openfga,
    error::ServiceError,
    workspaces::{
        ensure_workspace_membership::active_workspace_ids, CreateWorkspaceInput,
        UpdateWorkspaceInput, Workspace,
    },
};

pub(crate) async fn get_workspace(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    Ok(Json(
        require_relation(&state, &principal.user_id, &workspace_id, "member").await?,
    ))
}

pub(crate) async fn create_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateWorkspaceRequest>,
) -> Result<Json<Workspace>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    let (api_url, store_id, model_id) = fga(&state)?;
    let workspace = state
        .workspace_repository
        .create_workspace(CreateWorkspaceInput {
            name: name(&request.name)?,
            created_by: principal.user_id.clone(),
        })
        .await?;
    if let Err(cause) = openfga::write_workspace_relation(
        &state.client,
        api_url,
        store_id,
        model_id,
        &principal.user_id,
        "owner",
        &workspace.id,
    )
    .await
    {
        if let Err(cleanup) = state
            .workspace_repository
            .delete_workspace(&workspace.id)
            .await
        {
            error!(error=%cleanup,workspace_id=%workspace.id,"workspace metadata compensation failed after OpenFGA write failure");
        }
        return Err(cause);
    }
    Ok(Json(workspace))
}

pub(crate) async fn update_workspace(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateWorkspaceRequest>,
) -> Result<Json<Workspace>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    require_relation(&state, &principal.user_id, &workspace_id, "owner").await?;
    Ok(Json(
        state
            .workspace_repository
            .update_workspace(
                &workspace_id,
                UpdateWorkspaceInput {
                    name: name(&request.name)?,
                },
            )
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}

pub(crate) async fn archive_workspace(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    require_relation(&state, &principal.user_id, &workspace_id, "owner").await?;
    let active_workspace_ids = active_workspace_ids(
        &state.client,
        &state.settings,
        &state.workspace_repository,
        &principal.user_id,
    )
    .await?;
    if active_workspace_ids.len() <= 1 {
        return Err(ServiceError::Conflict(
            "a user must retain at least one active workspace".into(),
        ));
    }
    Ok(Json(
        state
            .workspace_repository
            .archive_workspace(&workspace_id)
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
