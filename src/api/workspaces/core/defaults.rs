use crate::{
    api::{
        state::AppState,
        workspaces::{core::helpers::principal, DefaultWorkspaceResponse},
    },
    error::ServiceError,
    workspaces::{ensure_workspace_membership::claim_verified_invitations, CreateWorkspaceInput},
};
use axum::{extract::State, http::HeaderMap, Json};
pub(crate) async fn provision_default_workspace(
    State(s): State<AppState>,
    h: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    let p = principal(&s, &h).await?;
    claim_verified_invitations(&s.workspace_repository, &p).await?;
    // A user who already has a default keeps it. A user with workspaces but no default
    // gets their first one, so an invite never creates "My workspace" next to it.
    let existing = match s
        .workspace_repository
        .get_default_workspace(&p.user_id)
        .await?
    {
        Some(workspace) => Some(workspace),
        None => s
            .workspace_repository
            .list_user_workspaces(&p.user_id)
            .await?
            .into_iter()
            .next(),
    };
    if let Some(workspace) = existing {
        return Ok(Json(DefaultWorkspaceResponse {
            workspace,
            created: false,
        }));
    }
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
