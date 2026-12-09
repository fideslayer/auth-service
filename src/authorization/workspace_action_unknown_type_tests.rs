use super::*;
use crate::authorization::{
    grants::{GrantAction, GrantResource},
    resource::Environment,
    workspace_action::workspace_action_fixtures::*,
};
use crate::workspaces::WorkspaceRole;

#[test]
fn unknown_resource_type_passes_only_full_members() {
    let unknown = resource("widget", Some(Environment::Staging));
    let owner = membership_with(WorkspaceRole::Owner);

    assert!(workspace_action_allowed(
        Some(&member()),
        &default_full(),
        false,
        WorkspaceAction::Read,
        Some(&unknown)
    ));
    assert!(!workspace_action_allowed(
        Some(&member()),
        &custom(rows_on(GrantResource::Runs, &[GrantAction::View])),
        false,
        WorkspaceAction::Read,
        Some(&unknown)
    ));
    assert!(!workspace_action_allowed(
        Some(&owner),
        &custom(Vec::new()),
        false,
        WorkspaceAction::Read,
        Some(&unknown)
    ));
}

#[test]
fn custom_owner_keeps_manage_access_on_an_unknown_resource_type() {
    let unknown = resource("widget", Some(Environment::Staging));
    let owner = membership_with(WorkspaceRole::Owner);

    assert!(workspace_action_allowed(
        Some(&owner),
        &custom(Vec::new()),
        false,
        WorkspaceAction::ManageAccess,
        Some(&unknown)
    ));
}
