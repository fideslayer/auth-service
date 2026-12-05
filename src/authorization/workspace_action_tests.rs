use super::*;
use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
    grants::{GrantAction, GrantResource},
    resource::Environment,
    workspace_action::workspace_action_fixtures::*,
};

#[test]
fn default_member_keeps_full_access() {
    let flow = resource("flow", Some(Environment::Production));

    assert!(workspace_action_allowed(
        Some(&member()),
        &default_full(),
        false,
        WorkspaceAction::Delete,
        Some(&flow)
    ));
}

#[test]
fn custom_member_with_no_rows_is_denied() {
    let flow = resource("flow", Some(Environment::Staging));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &custom(Vec::new()),
        false,
        WorkspaceAction::Read,
        Some(&flow)
    ));
}

#[test]
fn sole_member_with_no_rows_is_allowed() {
    let flow = resource("flow", Some(Environment::Staging));

    assert!(workspace_action_allowed(
        Some(&member()),
        &custom(Vec::new()),
        true,
        WorkspaceAction::Read,
        Some(&flow)
    ));
}

#[test]
fn legacy_edit_needs_edit_and_create_on_the_resource() {
    let flow = resource("flow", Some(Environment::Staging));
    let edit_only = rows_on(GrantResource::Flows, &[GrantAction::Edit]);
    let both = preset_grants(WorkspacePreset::Manager);

    assert!(!workspace_action_allowed(
        Some(&member()),
        &custom(edit_only),
        false,
        WorkspaceAction::Edit,
        Some(&flow)
    ));
    assert!(workspace_action_allowed(
        Some(&member()),
        &custom(both),
        false,
        WorkspaceAction::Edit,
        Some(&flow)
    ));
}

#[test]
fn manage_access_is_checked_on_the_access_resource_not_the_request_resource() {
    // A custom member who can create, edit and delete flows must not gain access
    // management by sending manage_access on a flow.
    let flow = resource("flow", Some(Environment::Staging));
    let flow_rows = rows_on(
        GrantResource::Flows,
        &[GrantAction::Create, GrantAction::Edit, GrantAction::Delete],
    );

    assert!(!workspace_action_allowed(
        Some(&member()),
        &custom(flow_rows),
        false,
        WorkspaceAction::ManageAccess,
        Some(&flow)
    ));
}

#[test]
fn manage_access_is_allowed_with_access_rows() {
    let flow = resource("flow", Some(Environment::Staging));
    let access_rows = rows_on(
        GrantResource::Access,
        &[GrantAction::Create, GrantAction::Edit, GrantAction::Delete],
    );

    assert!(workspace_action_allowed(
        Some(&member()),
        &custom(access_rows),
        false,
        WorkspaceAction::ManageAccess,
        Some(&flow)
    ));
}
