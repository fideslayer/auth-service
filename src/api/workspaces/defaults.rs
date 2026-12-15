use crate::{
    api::{
        state::AppState,
        workspaces::{helpers::principal, DefaultWorkspaceResponse},
    },
    error::ServiceError,
    workspaces::{
        ensure_workspace_membership::{active_workspace_ids, claim_verified_invitations},
        CreateWorkspaceInput,
    },
};
use axum::{extract::State, http::HeaderMap, Json};
pub(crate) async fn provision_default_workspace(
    State(s): State<AppState>,
    h: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    let p = principal(&s, &h).await?;
    // Only a user with no workspace yet gets an invited workspace back. Others keep their default.
    let had_workspace = !active_workspace_ids(&s.workspace_repository, &p.user_id)
        .await?
        .is_empty();
    let claimed = claim_verified_invitations(&s.workspace_repository, &p).await?;
    if !had_workspace && !claimed.is_empty() {
        let workspace = s
            .workspace_repository
            .get_workspaces(&claimed)
            .await?
            .into_iter()
            .next()
            .ok_or(ServiceError::NotFound)?;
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
