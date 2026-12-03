use crate::{
    api::{
        state::AppState,
        workspaces::{helpers::principal, DefaultWorkspaceResponse},
    },
    error::ServiceError,
    workspaces::CreateWorkspaceInput,
};
use axum::{extract::State, http::HeaderMap, Json};
pub(crate) async fn provision_default_workspace(
    State(s): State<AppState>,
    h: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    let p = principal(&s, &h).await?;
    let x = s
        .workspace_repository
        .provision_default_workspace(CreateWorkspaceInput {
            name: "My workspace".into(),
            created_by: p.user_id,
        })
        .await?;
    Ok(Json(DefaultWorkspaceResponse {
        workspace: x.workspace,
        created: x.created,
    }))
}
