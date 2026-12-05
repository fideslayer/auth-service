use super::*;
use crate::authorization::{
    grant_rules::{MemberAccess, PermissionsMode},
    grants::Grant,
};
use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

fn custom(grants: Vec<Grant>) -> MemberAccess {
    MemberAccess {
        mode: PermissionsMode::Custom,
        grants,
    }
}

#[test]
fn owner_keeps_access_management_in_custom_mode_with_no_rows() {
    let owner = WorkspaceMembership {
        workspace_id: "workspace_1".to_string(),
        user_id: "owner_1".to_string(),
        role: WorkspaceRole::Owner,
    };

    assert!(workspace_action_allowed(
        Some(&owner),
        &custom(Vec::new()),
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
}
