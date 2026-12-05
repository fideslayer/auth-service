use super::*;
use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
    grants::{
        GrantAction, GrantResource, SystemScope, ALL_ACTIONS, ALL_ENVIRONMENTS, ALL_RESOURCES,
    },
    resource::Environment,
};

const SYSTEM_A: &str = "system_a";

fn grant(action: GrantAction, resource: GrantResource) -> Grant {
    Grant {
        action,
        resource,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }
}

fn full_query(action: GrantAction, resource: GrantResource) -> GrantQuery<'static> {
    GrantQuery {
        action,
        resource,
        system_id: Some(SYSTEM_A),
        environment: Some(Environment::Production),
    }
}

#[test]
fn no_explicit_grants_means_full_access_except_approve_outside_runs() {
    for action in ALL_ACTIONS {
        for resource in ALL_RESOURCES {
            let query = full_query(action, resource);
            let expected = action != GrantAction::Approve || resource == GrantResource::Runs;
            assert_eq!(
                person_allows(&[], false, &query),
                expected,
                "{action:?} {resource:?}"
            );
        }
    }
}

#[test]
fn sole_member_keeps_full_access_despite_narrow_grants() {
    let narrow = vec![grant(GrantAction::View, GrantResource::Runs)];
    let edit_system = full_query(GrantAction::Edit, GrantResource::Systems);

    assert!(person_allows(&narrow, true, &edit_system));
    assert!(!person_allows(&narrow, false, &edit_system));
}

#[test]
fn explicit_grants_narrow_access_for_a_member() {
    let narrow = vec![grant(GrantAction::View, GrantResource::Runs)];

    assert!(person_allows(
        &narrow,
        false,
        &full_query(GrantAction::View, GrantResource::Runs)
    ));
    assert!(!person_allows(
        &narrow,
        false,
        &full_query(GrantAction::View, GrantResource::Flows)
    ));
}

#[test]
fn unknown_resource_type_has_no_grant_resource() {
    assert_eq!(
        GrantResource::from_resource_type("flow"),
        Some(GrantResource::Flows)
    );
    assert_eq!(
        GrantResource::from_resource_type("runs"),
        Some(GrantResource::Runs)
    );
    assert_eq!(GrantResource::from_resource_type("widget"), None);
}

#[test]
fn narrow_grants_fail_closed_without_environment_or_system() {
    let all_systems = vec![grant(GrantAction::Edit, GrantResource::Flows)];
    let only_a = vec![Grant {
        action: GrantAction::Edit,
        resource: GrantResource::Flows,
        systems: SystemScope::Only(vec![SYSTEM_A.to_string()]),
        environments: ALL_ENVIRONMENTS.to_vec(),
    }];
    let no_env = GrantQuery {
        action: GrantAction::Edit,
        resource: GrantResource::Flows,
        system_id: Some(SYSTEM_A),
        environment: None,
    };
    let no_system = GrantQuery {
        action: GrantAction::Edit,
        resource: GrantResource::Flows,
        system_id: None,
        environment: Some(Environment::Staging),
    };

    assert!(!person_allows(&all_systems, false, &no_env));
    assert!(!person_allows(&only_a, false, &no_system));
    assert!(person_allows(&all_systems, false, &no_system));
}

#[test]
fn agent_without_grants_takes_its_person_access() {
    let viewer = preset_grants(WorkspacePreset::Viewer);
    let edit_flow = full_query(GrantAction::Edit, GrantResource::Flows);

    assert!(!agent_allows(&[], &viewer, false, &edit_flow));
    assert!(agent_allows(&[], &[], false, &edit_flow));
}

#[test]
fn sole_member_agent_is_bounded_by_its_own_grants() {
    let agent = vec![grant(GrantAction::View, GrantResource::Runs)];
    let edit_run = full_query(GrantAction::Edit, GrantResource::Runs);

    assert!(!agent_allows(&agent, &[], true, &edit_run));
    assert!(agent_allows(
        &agent,
        &[],
        true,
        &full_query(GrantAction::View, GrantResource::Runs)
    ));
}
