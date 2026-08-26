use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

/// Returns whether a membership grants the requested workspace action.
pub(crate) fn workspace_action_allowed(
    membership: Option<&WorkspaceMembership>,
    action: &str,
) -> bool {
    let owner =
        membership.is_some_and(|membership| matches!(membership.role, WorkspaceRole::Owner));
    match action {
        "view" | "read" | "edit" | "write" | "run" => membership.is_some(),
        "delete" | "manage_access" => owner,
        _ => false,
    }
}
