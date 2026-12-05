use super::*;
use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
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

fn membership() -> WorkspaceMembership {
    WorkspaceMembership {
        workspace_id: "workspace_1".to_string(),
        user_id: "user_1".to_string(),
        role: WorkspaceRole::Member,
    }
}

#[test]
fn only_members_with_access_rights_may_change_the_mode() {
    let rights = preset_grants(WorkspacePreset::Manager);
    let no_access_rows = custom(Vec::new());

    assert!(!may_manage_permissions_mode(
        Some(&membership()),
        &no_access_rows,
        false,
        "workspace_1"
    ));
    assert!(may_manage_permissions_mode(
        Some(&membership()),
        &MemberAccess::default(),
        false,
        "workspace_1"
    ));
    assert!(!may_manage_permissions_mode(
        Some(&membership()),
        &custom(rights),
        false,
        "workspace_1"
    ));
}

#[test]
fn owner_keeps_access_management_in_custom_mode_with_no_rows() {
    let owner = WorkspaceMembership {
        workspace_id: "workspace_1".to_string(),
        user_id: "owner_1".to_string(),
        role: WorkspaceRole::Owner,
    };

    assert!(may_manage_permissions_mode(
        Some(&owner),
        &custom(Vec::new()),
        false,
        "workspace_1"
    ));
}
