use super::*;
use crate::authorization::{
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS, ALL_RESOURCES},
    resource::Environment,
    workspace_action::workspace_action_fixtures::*,
};

/// Rows for one action on every resource type.
fn everywhere(action: GrantAction) -> Vec<Grant> {
    ALL_RESOURCES
        .iter()
        .map(|&resource| Grant {
            action,
            resource,
            systems: SystemScope::All,
            environments: ALL_ENVIRONMENTS.to_vec(),
        })
        .collect()
}

#[test]
fn no_resource_manage_access_is_denied_for_flow_rows() {
    let flow_editor = custom(rows_on(
        GrantResource::Flows,
        &[GrantAction::Create, GrantAction::Edit, GrantAction::Delete],
    ));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &flow_editor,
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
}

#[test]
fn no_resource_manage_access_is_allowed_with_access_rows() {
    let access_admin = custom(rows_on(
        GrantResource::Access,
        &[GrantAction::Create, GrantAction::Edit, GrantAction::Delete],
    ));

    assert!(workspace_action_allowed(
        Some(&member()),
        &access_admin,
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
}

#[test]
fn no_resource_delete_on_runs_only_is_denied_workspace_wide() {
    let runs_deleter = custom(rows_on(GrantResource::Runs, &[GrantAction::Delete]));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &runs_deleter,
        false,
        WorkspaceAction::Delete,
        None
    ));
}

#[test]
fn no_resource_delete_on_every_resource_type_is_allowed() {
    let deleter = custom(everywhere(GrantAction::Delete));

    assert!(workspace_action_allowed(
        Some(&member()),
        &deleter,
        false,
        WorkspaceAction::Delete,
        None
    ));
}

#[test]
fn no_resource_read_needs_view_on_every_resource_type() {
    let runs_viewer = custom(rows_on(GrantResource::Runs, &[GrantAction::View]));
    let all_viewer = custom(everywhere(GrantAction::View));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &runs_viewer,
        false,
        WorkspaceAction::Read,
        None
    ));
    assert!(workspace_action_allowed(
        Some(&member()),
        &all_viewer,
        false,
        WorkspaceAction::Read,
        None
    ));
}

#[test]
fn no_membership_is_denied() {
    let flow = resource("flow", Some(Environment::Staging));

    assert!(!workspace_action_allowed(
        None,
        &default_full(),
        true,
        WorkspaceAction::Read,
        Some(&flow)
    ));
}

#[test]
fn owner_keeps_access_management_in_custom_mode_with_no_rows() {
    let owner = membership_with(WorkspaceRole::Owner);

    assert!(workspace_action_allowed(
        Some(&owner),
        &custom(Vec::new()),
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
}
