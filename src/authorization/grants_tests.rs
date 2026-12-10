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
fn agent_never_exceeds_its_person() {
    let viewer = preset_grants(WorkspacePreset::Viewer);
    let agent = vec![grant(GrantAction::Edit, GrantResource::Flows)];
    let query = GrantQuery {
        action: GrantAction::Edit,
        resource: GrantResource::Flows,
        system_id: Some(SYSTEM_A),
        environment: Some(Environment::Staging),
    };

    assert!(allows(&agent, &query));
    assert!(!agent_allows(
        &agent,
        PermissionsMode::Custom,
        PermissionsMode::Custom,
        &viewer,
        false,
        &query
    ));
}

#[test]
fn presets_never_build_approve_outside_runs() {
    for preset in [
        WorkspacePreset::MemberFull,
        WorkspacePreset::Owner,
        WorkspacePreset::Manager,
    ] {
        for grant in preset_grants(preset) {
            assert!(
                grant.action != GrantAction::Approve || grant.resource == GrantResource::Runs,
                "{preset:?} builds approve on {:?}",
                grant.resource
            );
        }
    }
}

#[test]
fn nightly_key_creates_and_approves_runs_on_chosen_systems_only() {
    let scope = SystemScope::Only(vec![SYSTEM_A.to_string()]);
    let envs = vec![Environment::Staging, Environment::Preview];
    let nightly = [GrantAction::Create, GrantAction::Approve].map(|action| Grant {
        action,
        resource: GrantResource::Runs,
        systems: scope.clone(),
        environments: envs.clone(),
    });

    assert!(can(
        &nightly,
        GrantAction::Create,
        GrantResource::Runs,
        SYSTEM_A,
        Environment::Staging
    ));
    assert!(can(
        &nightly,
        GrantAction::Approve,
        GrantResource::Runs,
        SYSTEM_A,
        Environment::Preview
    ));
    assert!(!can(
        &nightly,
        GrantAction::Approve,
        GrantResource::Runs,
        SYSTEM_B,
        Environment::Staging
    ));
    assert!(!can(
        &nightly,
        GrantAction::Approve,
        GrantResource::Runs,
        SYSTEM_A,
        Environment::Production
    ));
    assert!(!can(
        &nightly,
        GrantAction::Delete,
        GrantResource::Runs,
        SYSTEM_A,
        Environment::Staging
    ));
    assert!(!can(
        &nightly,
        GrantAction::Create,
        GrantResource::Systems,
        SYSTEM_A,
        Environment::Staging
    ));
}
