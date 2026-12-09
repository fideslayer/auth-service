use super::*;
use crate::authorization::grant_rules::{agent_allows, PermissionsMode};
use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
    resource::Environment,
};

const SYSTEM_A: &str = "system_a";
const SYSTEM_B: &str = "system_b";

fn grant(action: GrantAction, resource: GrantResource) -> Grant {
    Grant {
        action,
        resource,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }
}

fn can(
    grants: &[Grant],
    action: GrantAction,
    resource: GrantResource,
    system: &str,
    env: Environment,
) -> bool {
    allows(
        grants,
        &GrantQuery {
            action,
            resource,
            system_id: Some(system),
            environment: Some(env),
        },
    )
}

#[test]
fn agent_writes_everything_but_cannot_delete() {
    let owner = preset_grants(WorkspacePreset::Owner);
    let agent: Vec<Grant> = [GrantAction::View, GrantAction::Create, GrantAction::Edit]
        .into_iter()
        .flat_map(|action| {
            ALL_RESOURCES
                .iter()
                .map(move |&resource| grant(action, resource))
        })
        .collect();
    let check = |action, resource, system, env| {
        agent_allows(
            &agent,
            PermissionsMode::Custom,
            PermissionsMode::Custom,
            &owner,
            false,
            &GrantQuery {
                action,
                resource,
                system_id: Some(system),
                environment: Some(env),
            },
        )
    };

    assert!(check(
        GrantAction::Create,
        GrantResource::Flows,
        SYSTEM_A,
        Environment::Production
    ));
    assert!(check(
        GrantAction::Edit,
        GrantResource::Systems,
        SYSTEM_B,
        Environment::Staging
    ));
    assert!(!check(
        GrantAction::Delete,
        GrantResource::Runs,
        SYSTEM_A,
        Environment::Staging
    ));
}

#[test]
fn maya_views_everything_and_crud_runs_but_not_systems() {
    let mut maya = preset_grants(WorkspacePreset::Viewer);
    for action in [GrantAction::Create, GrantAction::Edit, GrantAction::Delete] {
        maya.push(grant(action, GrantResource::Runs));
    }
    let env = Environment::Production;

    assert!(can(
        &maya,
        GrantAction::View,
        GrantResource::Systems,
        SYSTEM_A,
        env
    ));
    assert!(can(
        &maya,
        GrantAction::Delete,
        GrantResource::Runs,
        SYSTEM_A,
        Environment::Staging
    ));
    assert!(!can(
        &maya,
        GrantAction::Create,
        GrantResource::Systems,
        SYSTEM_A,
        env
    ));
    assert!(!can(
        &maya,
        GrantAction::Edit,
        GrantResource::Systems,
        SYSTEM_A,
        env
    ));
}
