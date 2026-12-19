use crate::{
    auth::AuthenticatedPrincipal,
    authorization::{resolve, WorkspaceAction},
    error::ServiceError,
    workspaces::DynWorkspaceRepository,
};

/// Derives the MCP capabilities allowed by the principal's workspaces. A person,
/// an agent or a key counts through the rows that decide it: a custom member's
/// capabilities follow its rows, and an agent is never wider than its person.
pub(crate) async fn derive_mcp_capabilities(
    repository: &DynWorkspaceRepository,
    principal: &AuthenticatedPrincipal,
) -> Result<Vec<String>, ServiceError> {
    let mut accessors = Vec::new();
    for workspace_id in &principal.workspace_ids {
        if let Some(accessor) = resolve(repository, workspace_id, &principal.user_id).await? {
            accessors.push(accessor);
        }
    }
    Ok([WorkspaceAction::Read, WorkspaceAction::Write]
        .into_iter()
        .filter(|&action| {
            accessors
                .iter()
                .any(|accessor| accessor.allows(action, None))
        })
        .map(|action| action.as_str().to_owned())
        .collect())
}
