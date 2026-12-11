use super::*;
use crate::authorization::{
    grants::{Grant, GrantAction, GrantResource, SystemScope},
    resource::Environment,
    workspace_action::workspace_action_fixtures::*,
};

#[test]
fn approve_deserializes_from_its_wire_name() {
    let parsed: WorkspaceAction = serde_json::from_str("\"approve\"").unwrap();

    assert_eq!(parsed, WorkspaceAction::Approve);
    assert_eq!(parsed.as_str(), "approve");
}

#[test]
fn approve_on_runs_allowed_with_approve_grant() {
    let approver = custom(rows_on(GrantResource::Runs, &[GrantAction::Approve]));

    assert!(workspace_action_allowed(
        Some(&member()),
        &approver,
        false,
        WorkspaceAction::Approve,
        Some(&resource("runs", Some(Environment::Staging))),
    ));
}

#[test]
fn approve_on_runs_denied_to_view_only_member() {
    let viewer = custom(rows_on(GrantResource::Runs, &[GrantAction::View]));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &viewer,
        false,
        WorkspaceAction::Approve,
        Some(&resource("runs", Some(Environment::Staging))),
    ));
}

#[test]
fn approve_on_runs_denied_outside_granted_environment() {
    let staging_only = custom(vec![Grant {
        action: GrantAction::Approve,
        resource: GrantResource::Runs,
        systems: SystemScope::All,
        environments: vec![Environment::Staging],
    }]);

    assert!(!workspace_action_allowed(
        Some(&member()),
        &staging_only,
        false,
        WorkspaceAction::Approve,
        Some(&resource("runs", Some(Environment::Production))),
    ));
}

#[test]
fn approve_on_systems_denied_with_runs_only_grant() {
    let approver = custom(rows_on(GrantResource::Runs, &[GrantAction::Approve]));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &approver,
        false,
        WorkspaceAction::Approve,
        Some(&resource("systems", Some(Environment::Staging))),
    ));
}

#[test]
fn approve_stays_allowed_for_default_full_member() {
    assert!(workspace_action_allowed(
        Some(&member()),
        &default_full(),
        false,
        WorkspaceAction::Approve,
        Some(&resource("runs", Some(Environment::Production))),
    ));
}

#[test]
fn approve_denied_for_missing_membership() {
    assert!(!workspace_action_allowed(
        None,
        &default_full(),
        false,
        WorkspaceAction::Approve,
        Some(&resource("runs", Some(Environment::Staging))),
    ));
}
