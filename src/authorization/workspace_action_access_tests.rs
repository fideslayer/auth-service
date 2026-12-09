use super::*;
use crate::authorization::{
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    resource::{Environment, ResourceAttributes},
    workspace_action::workspace_action_fixtures::*,
};

fn access_rows(systems: SystemScope, environments: Vec<Environment>) -> Vec<Grant> {
    [GrantAction::Create, GrantAction::Edit, GrantAction::Delete]
        .into_iter()
        .map(|action| Grant {
            action,
            resource: GrantResource::Access,
            systems: systems.clone(),
            environments: environments.clone(),
        })
        .collect()
}

fn system_resource(system: &str) -> ResourceAttributes {
    ResourceAttributes {
        system_id: Some(system.to_string()),
        ..resource("flow", Some(Environment::Staging))
    }
}

#[test]
fn manage_access_on_a_system_scoped_access_row_follows_the_request_system() {
    let system_a_admin = custom(access_rows(
        SystemScope::Only(vec!["system_a".into()]),
        ALL_ENVIRONMENTS.to_vec(),
    ));

    assert!(workspace_action_allowed(
        Some(&member()),
        &system_a_admin,
        false,
        WorkspaceAction::ManageAccess,
        Some(&system_resource("system_a"))
    ));
    assert!(!workspace_action_allowed(
        Some(&member()),
        &system_a_admin,
        false,
        WorkspaceAction::ManageAccess,
        Some(&system_resource("system_b"))
    ));
}

#[test]
fn workspace_wide_manage_access_needs_access_rows_on_every_system() {
    let system_a_admin = custom(access_rows(
        SystemScope::Only(vec!["system_a".into()]),
        ALL_ENVIRONMENTS.to_vec(),
    ));
    let every_system_admin = custom(access_rows(SystemScope::All, ALL_ENVIRONMENTS.to_vec()));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &system_a_admin,
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
    assert!(workspace_action_allowed(
        Some(&member()),
        &every_system_admin,
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
}

#[test]
fn workspace_wide_manage_access_ignores_the_environment_of_access_rows() {
    let staging_admin = custom(access_rows(SystemScope::All, vec![Environment::Staging]));

    assert!(workspace_action_allowed(
        Some(&member()),
        &staging_admin,
        false,
        WorkspaceAction::ManageAccess,
        None
    ));
}
