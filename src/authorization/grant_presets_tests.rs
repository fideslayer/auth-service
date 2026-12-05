use super::*;
use crate::authorization::workspace_action::WorkspaceAction;
use crate::authorization::{
    grants::{allows, legacy_actions, GrantQuery},
    resource::Environment,
};

const SYSTEM_A: &str = "system_a";

fn can(grants: &[Grant], action: GrantAction, resource: GrantResource, env: Environment) -> bool {
    allows(
        grants,
        &GrantQuery {
            action,
            resource,
            system_id: Some(SYSTEM_A),
            environment: Some(env),
        },
    )
}

#[test]
fn owner_preset_covers_every_legacy_action_in_every_environment() {
    let owner = preset_grants(WorkspacePreset::Owner);
    let legacy = [
        WorkspaceAction::View,
        WorkspaceAction::Read,
        WorkspaceAction::Edit,
        WorkspaceAction::Write,
        WorkspaceAction::Run,
        WorkspaceAction::ManageAccess,
        WorkspaceAction::Delete,
    ];

    for action in legacy {
        for &grant_action in legacy_actions(action) {
            for env in ALL_ENVIRONMENTS {
                assert!(
                    can(&owner, grant_action, GrantResource::Runs, env),
                    "{action:?} -> {grant_action:?} in {env:?}"
                );
            }
        }
    }
}

#[test]
fn viewer_preset_keeps_view_only_for_legacy_read() {
    let viewer = preset_grants(WorkspacePreset::Viewer);

    assert_eq!(legacy_actions(WorkspaceAction::Read), &[GrantAction::View]);
    assert!(can(
        &viewer,
        GrantAction::View,
        GrantResource::Flows,
        Environment::Staging
    ));
    assert!(!can(
        &viewer,
        GrantAction::Edit,
        GrantResource::Flows,
        Environment::Staging
    ));
}

#[test]
fn manager_preset_crud_flows_and_approves_runs_but_not_systems() {
    let manager = preset_grants(WorkspacePreset::Manager);
    let env = Environment::Production;

    assert!(can(
        &manager,
        GrantAction::Delete,
        GrantResource::Flows,
        env
    ));
    assert!(can(
        &manager,
        GrantAction::Approve,
        GrantResource::Runs,
        Environment::Staging
    ));
    assert!(!can(
        &manager,
        GrantAction::Edit,
        GrantResource::Systems,
        env
    ));
}

#[test]
fn member_full_preset_matches_access_without_grants() {
    let member_full = preset_grants(WorkspacePreset::MemberFull);

    for action in ALL_ACTIONS {
        for resource in ALL_RESOURCES {
            for env in ALL_ENVIRONMENTS {
                let query = GrantQuery {
                    action,
                    resource,
                    system_id: Some(SYSTEM_A),
                    environment: Some(env),
                };
                let expected = action != GrantAction::Approve || resource == GrantResource::Runs;
                assert_eq!(
                    allows(&member_full, &query),
                    expected,
                    "{action:?} {resource:?} {env:?}"
                );
            }
        }
    }
}
