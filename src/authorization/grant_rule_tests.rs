use super::*;
use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
    grants::{Grant, GrantAction, GrantQuery, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    resource::Environment,
};

const SYSTEM_A: &str = "system_a";

fn query(action: GrantAction, resource: GrantResource) -> GrantQuery<'static> {
    GrantQuery {
        action,
        resource,
        system_id: SYSTEM_A,
        environment: Environment::Staging,
    }
}

fn view_runs() -> Vec<Grant> {
    vec![Grant {
        action: GrantAction::View,
        resource: GrantResource::Runs,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }]
}

#[test]
fn custom_member_with_all_grants_removed_has_no_access() {
    let q = query(GrantAction::View, GrantResource::Runs);

    assert!(!person_allows(PermissionsMode::Custom, &[], false, &q));
}

#[test]
fn sole_member_keeps_full_access_even_when_custom_and_empty() {
    let q = query(GrantAction::Delete, GrantResource::Systems);

    assert!(person_allows(PermissionsMode::Custom, &[], true, &q));
}

#[test]
fn default_full_member_has_member_full_access() {
    let q = query(GrantAction::Delete, GrantResource::Access);

    assert!(person_allows(PermissionsMode::DefaultFull, &[], false, &q));
}

#[test]
fn custom_member_gets_only_its_rows() {
    let q = query(GrantAction::Edit, GrantResource::Runs);

    assert!(!person_allows(
        PermissionsMode::Custom,
        &view_runs(),
        false,
        &q
    ));
}

#[test]
fn workspace_key_with_no_grants_is_denied() {
    let q = query(GrantAction::View, GrantResource::Runs);

    assert!(!key_allows(&[], &q));
}

#[test]
fn agent_with_no_grants_gets_exactly_its_persons_access() {
    let person = view_runs();
    for action in [GrantAction::View, GrantAction::Edit] {
        for resource in [GrantResource::Runs, GrantResource::Systems] {
            let q = query(action, resource);
            assert_eq!(
                agent_allows(&[], PermissionsMode::Custom, &person, false, &q),
                person_allows(PermissionsMode::Custom, &person, false, &q),
                "{action:?} {resource:?}"
            );
        }
    }
}

#[test]
fn member_full_includes_delete_and_access_management() {
    let member_full = preset_grants(WorkspacePreset::MemberFull);

    assert!(allows(
        &member_full,
        &query(GrantAction::Delete, GrantResource::Runs)
    ));
    assert!(allows(
        &member_full,
        &query(GrantAction::Create, GrantResource::Access)
    ));
    assert!(allows(
        &member_full,
        &query(GrantAction::Delete, GrantResource::Access)
    ));
}
