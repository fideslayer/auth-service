use axum::{extract::State, http::HeaderMap, Json};

use crate::{
    api::{state::AppState, workspaces::helpers::principal},
    error::ServiceError,
    workspaces::Workspace,
};

pub(crate) async fn list_workspaces(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Workspace>>, ServiceError> {
    let mut principal = principal(&state, &headers).await?;
    crate::workspaces::ensure_workspace_membership::ensure_workspace_membership(
        &state.client,
        &state.settings,
        &state.workspace_repository,
        &mut principal,
    )
    .await?;
    Ok(Json(
        state
            .workspace_repository
            .get_workspaces(&principal.workspace_ids)
            .await?
            .into_iter()
            .filter(|workspace| workspace.archived_at.is_none())
            .collect(),
    ))
}
