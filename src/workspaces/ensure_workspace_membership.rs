use crate::{
    auth::AuthenticatedPrincipal,
    error::ServiceError,
    workspaces::{CreateWorkspaceInput, DynWorkspaceRepository},
};
pub(crate) async fn active_workspace_ids(
    repository: &DynWorkspaceRepository,
    user_id: &str,
) -> Result<Vec<String>, ServiceError> {
    Ok(repository
        .list_user_workspaces(user_id)
        .await?
        .into_iter()
        .map(|w| w.id)
        .collect())
}
pub(crate) async fn ensure_workspace_membership(
    repository: &DynWorkspaceRepository,
    principal: &mut AuthenticatedPrincipal,
) -> Result<(), ServiceError> {
    let ids = active_workspace_ids(repository, &principal.user_id).await?;
    if ids.is_empty() {
        let p = repository
            .provision_default_workspace(CreateWorkspaceInput {
                name: "My workspace".into(),
                created_by: principal.user_id.clone(),
            })
            .await?;
        principal.workspace_ids = vec![p.workspace.id];
    } else {
        principal.workspace_ids = ids;
    }
    Ok(())
}
