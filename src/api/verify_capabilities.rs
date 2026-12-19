use crate::{
    auth::AuthenticatedPrincipal,
    authorization::{grant_rules::MemberAccess, workspace_action_allowed, WorkspaceAction},
    error::ServiceError,
    workspaces::{DynWorkspaceRepository, WorkspaceMembership},
};

/// Derives the MCP capabilities allowed by the principal's active memberships.
/// A custom member's capabilities follow its grant rows.
pub(crate) async fn derive_mcp_capabilities(
    repository: &DynWorkspaceRepository,
    principal: &AuthenticatedPrincipal,
) -> Result<Vec<String>, ServiceError> {
    let mut memberships: Vec<(WorkspaceMembership, MemberAccess, bool)> = Vec::new();
    for workspace_id in &principal.workspace_ids {
        let membership = repository
            .get_membership(workspace_id, &principal.user_id)
            .await?;
        let access = repository
            .get_member_access(workspace_id, &principal.user_id)
            .await?;
        if let (Some(membership), Some(access)) = (membership, access) {
            let sole_member = access.mode
                == crate::authorization::grant_rules::PermissionsMode::Custom
                && repository.count_memberships(workspace_id).await? == 1;
            memberships.push((membership, access, sole_member));
        }
    }
    Ok([WorkspaceAction::Read, WorkspaceAction::Write]
        .into_iter()
        .filter(|action| {
            memberships.iter().any(|(membership, access, sole_member)| {
                workspace_action_allowed(Some(membership), access, *sole_member, *action, None)
            })
        })
        .map(|action| action.as_str().to_owned())
        .collect())
}
