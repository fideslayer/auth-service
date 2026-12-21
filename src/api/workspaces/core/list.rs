use axum::{extract::State, http::HeaderMap, Json};

use crate::{
    api::{state::AppState, workspaces::core::helpers::user_principal},
    error::ServiceError,
    workspaces::Workspace,
};

pub(crate) async fn list_workspaces(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Workspace>>, ServiceError> {
    let mut principal = user_principal(&state, &headers).await?;
    crate::workspaces::ensure_workspace_membership::ensure_workspace_membership(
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
