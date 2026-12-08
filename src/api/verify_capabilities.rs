use crate::{
    auth::AuthenticatedPrincipal,
    authorization::{workspace_action_allowed, WorkspaceAction},
    error::ServiceError,
    workspaces::DynWorkspaceRepository,
};

/// Derives the MCP capabilities allowed by the principal's active memberships.
pub(crate) async fn derive_mcp_capabilities(
    repository: &DynWorkspaceRepository,
    principal: &AuthenticatedPrincipal,
) -> Result<Vec<String>, ServiceError> {
    let mut memberships = Vec::new();
    for workspace_id in &principal.workspace_ids {
        if let Some(membership) = repository
            .get_membership(workspace_id, &principal.user_id)
            .await?
        {
            memberships.push(membership);
        }
    }
    Ok([WorkspaceAction::Read, WorkspaceAction::Write]
        .into_iter()
        .filter(|action| {
            memberships
                .iter()
                .any(|membership| workspace_action_allowed(Some(membership), *action))
        })
        .map(|action| action.as_str().to_owned())
        .collect())
}
