use axum::{extract::State, http::HeaderMap, Json};

use crate::{
    api::{
        state::AppState,
        workspaces::{
            helpers::{fga, principal},
            DefaultWorkspaceResponse,
        },
    },
    authorization::openfga,
    error::ServiceError,
    workspaces::{CreateWorkspaceInput, ProvisionedWorkspace},
};

pub(crate) async fn provision_default_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    let principal = principal(&state, &headers).await?;
    let (api_url, store_id, model_id) = fga(&state)?;
    let ProvisionedWorkspace { workspace, created } = state
        .workspace_repository
        .provision_default_workspace(CreateWorkspaceInput {
            name: "My workspace".into(),
            created_by: principal.user_id.clone(),
        })
        .await?;
    openfga::write_workspace_relation(
        &state.client,
        api_url,
        store_id,
        model_id,
        &principal.user_id,
        "owner",
        &workspace.id,
    )
    .await?;
    Ok(Json(DefaultWorkspaceResponse { workspace, created }))
}
