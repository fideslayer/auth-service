use serde::Deserialize;
use utoipa::ToSchema;

use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkspaceAction {
    View,
    Read,
    Edit,
    Write,
    Run,
    ManageAccess,
    Delete,
}

impl WorkspaceAction {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Read => "read",
            Self::Edit => "edit",
            Self::Write => "write",
            Self::Run => "run",
            Self::ManageAccess => "manage_access",
            Self::Delete => "delete",
        }
    }
}

/// Returns whether a membership grants the requested workspace action.
pub(crate) fn workspace_action_allowed(
    membership: Option<&WorkspaceMembership>,
    action: WorkspaceAction,
) -> bool {
    let owner =
        membership.is_some_and(|membership| matches!(membership.role, WorkspaceRole::Owner));
    match action {
        WorkspaceAction::View
        | WorkspaceAction::Read
        | WorkspaceAction::Edit
        | WorkspaceAction::Write
        | WorkspaceAction::Run => membership.is_some(),
        WorkspaceAction::ManageAccess | WorkspaceAction::Delete => owner,
    }
}
