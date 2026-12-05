use super::*;
use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
    grants::{Grant, GrantAction, SystemScope, ALL_ENVIRONMENTS},
    resource::Environment,
};
use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

fn membership() -> WorkspaceMembership {
    WorkspaceMembership {
        workspace_id: "workspace_1".to_string(),
        user_id: "user_1".to_string(),
        role: WorkspaceRole::Member,
    }
}

fn flow_in(environment: Option<Environment>) -> ResourceAttributes {
    ResourceAttributes {
        resource_type: "flow".to_string(),
        resource_id: "flow_1".to_string(),
        workspace_id: "workspace_1".to_string(),
        classification: None,
        environment,
        system_id: Some("system_a".to_string()),
    }
}

fn custom(grants: Vec<Grant>) -> MemberAccess {
    MemberAccess {
        mode: PermissionsMode::Custom,
        grants,
    }
}

#[test]
fn default_member_keeps_full_access() {
    let access = MemberAccess::default();
    let resource = flow_in(Some(Environment::Production));

    assert!(workspace_action_allowed(
        Some(&membership()),
        &access,
        false,
        WorkspaceAction::Delete,
        Some(&resource)
    ));
}

#[test]
fn custom_member_with_no_rows_is_denied() {
    let resource = flow_in(Some(Environment::Staging));

    assert!(!workspace_action_allowed(
        Some(&membership()),
        &custom(Vec::new()),
        false,
        WorkspaceAction::Read,
        Some(&resource)
    ));
}

#[test]
fn sole_member_with_no_rows_is_allowed() {
    let resource = flow_in(Some(Environment::Staging));

    assert!(workspace_action_allowed(
        Some(&membership()),
        &custom(Vec::new()),
        true,
        WorkspaceAction::Read,
        Some(&resource)
    ));
}

#[test]
fn legacy_edit_needs_edit_and_create_on_the_resource() {
    let edit_only = vec![Grant {
        action: GrantAction::Edit,
        resource: GrantResource::Flows,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }];
    let resource = flow_in(Some(Environment::Staging));

    assert!(!workspace_action_allowed(
        Some(&membership()),
        &custom(edit_only),
        false,
        WorkspaceAction::Edit,
        Some(&resource)
    ));
    let both = preset_grants(WorkspacePreset::Manager);
    assert!(workspace_action_allowed(
        Some(&membership()),
        &custom(both),
        false,
        WorkspaceAction::Edit,
        Some(&resource)
    ));
}

#[test]
fn no_resource_denies_a_custom_member_even_with_rows() {
    let rows = preset_grants(WorkspacePreset::Owner);

    assert!(!workspace_action_allowed(
        Some(&membership()),
        &custom(rows),
        false,
        WorkspaceAction::Read,
        None
    ));
}

#[test]
fn no_membership_is_denied() {
    let resource = flow_in(Some(Environment::Staging));

    assert!(!workspace_action_allowed(
        None,
        &MemberAccess::default(),
        true,
        WorkspaceAction::Read,
        Some(&resource)
    ));
}
