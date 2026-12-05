use super::*;
use crate::authorization::{
    grants::{GrantAction, GrantResource},
    resource::Environment,
    workspace_action::workspace_action_fixtures::*,
};
use crate::workspaces::WorkspaceRole;

#[test]
fn unknown_resource_type_passes_full_and_owner_and_denies_custom_members() {
    let unknown = resource("widget", Some(Environment::Staging));
    let owner = membership_with(WorkspaceRole::Owner);

    assert!(workspace_action_allowed(
        Some(&member()),
        &default_full(),
        false,
        WorkspaceAction::Read,
        Some(&unknown)
    ));
    assert!(workspace_action_allowed(
        Some(&owner),
        &custom(Vec::new()),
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
}

#[test]
fn no_resource_allows_a_custom_member_whose_rows_cover_the_action() {
    let view_rows = custom(rows_on(GrantResource::Runs, &[GrantAction::View]));

    assert!(workspace_action_allowed(
        Some(&member()),
        &view_rows,
        false,
        WorkspaceAction::Read,
        None
    ));
    assert!(!workspace_action_allowed(
        Some(&member()),
        &view_rows,
        false,
        WorkspaceAction::Write,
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
