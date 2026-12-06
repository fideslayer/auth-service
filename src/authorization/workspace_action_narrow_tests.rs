use super::*;
use crate::authorization::{
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS, ALL_RESOURCES},
    resource::Environment,
    workspace_action::workspace_action_fixtures::*,
};

/// Rows for each action on every resource type, with the given scope.
fn on_every_type(
    actions: &[GrantAction],
    systems: SystemScope,
    environments: Vec<Environment>,
) -> Vec<Grant> {
    actions
        .iter()
        .flat_map(|&action| {
            let (systems, environments) = (systems.clone(), environments.clone());
            ALL_RESOURCES.iter().map(move |&resource| Grant {
                action,
                resource,
                systems: systems.clone(),
                environments: environments.clone(),
            })
        })
        .collect()
}

#[test]
fn narrow_system_rows_do_not_grant_workspace_wide_delete() {
    let one_system = custom(on_every_type(
        &[GrantAction::Delete],
        SystemScope::Only(vec!["system_a".into()]),
        ALL_ENVIRONMENTS.to_vec(),
    ));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &one_system,
        false,
        WorkspaceAction::Delete,
        None
    ));
}

#[test]
fn narrow_environment_rows_do_not_grant_workspace_wide_read() {
    let one_environment = custom(on_every_type(
        &[GrantAction::View],
        SystemScope::All,
        vec![Environment::Staging],
    ));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &one_environment,
        false,
        WorkspaceAction::Read,
        None
    ));
}

#[test]
fn wide_rows_still_grant_workspace_wide_read() {
    let wide = custom(on_every_type(
        &[GrantAction::View],
        SystemScope::All,
        ALL_ENVIRONMENTS.to_vec(),
    ));

    assert!(workspace_action_allowed(
        Some(&member()),
        &wide,
        false,
        WorkspaceAction::Read,
        None
    ));
}

#[test]
fn write_needs_edit_and_create_on_every_type_not_across_two_types() {
    let edit_runs_create_flows = custom(vec![
        Grant {
            action: GrantAction::Edit,
            resource: GrantResource::Runs,
            systems: SystemScope::All,
            environments: ALL_ENVIRONMENTS.to_vec(),
        },
        Grant {
            action: GrantAction::Create,
            resource: GrantResource::Flows,
            systems: SystemScope::All,
            environments: ALL_ENVIRONMENTS.to_vec(),
        },
    ]);
    let both_everywhere = custom(on_every_type(
        &[GrantAction::Edit, GrantAction::Create],
        SystemScope::All,
        ALL_ENVIRONMENTS.to_vec(),
    ));

    assert!(!workspace_action_allowed(
        Some(&member()),
        &edit_runs_create_flows,
        false,
        WorkspaceAction::Write,
        None
    ));
    assert!(workspace_action_allowed(
        Some(&member()),
        &both_everywhere,
        false,
        WorkspaceAction::Write,
        None
    ));
}

#[test]
fn content_actions_need_no_access_rows_without_a_resource() {
    let content = [
        GrantResource::Runs,
        GrantResource::Flows,
        GrantResource::Systems,
        GrantResource::Reports,
    ];
    let editor: Vec<Grant> = content
        .iter()
        .flat_map(|&resource| {
            [GrantAction::Edit, GrantAction::Create].map(|action| Grant {
                action,
                resource,
                systems: SystemScope::All,
                environments: ALL_ENVIRONMENTS.to_vec(),
            })
        })
        .collect();
    let access = custom(editor);

    assert!(workspace_action_allowed(
        Some(&member()),
        &access,
        false,
        WorkspaceAction::Write,
        None
    ));
}
