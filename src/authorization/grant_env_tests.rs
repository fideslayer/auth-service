use super::*;
use crate::authorization::{
    grants::{Grant, GrantAction, GrantResource, SystemScope},
    resource::Environment,
};

fn query(
    action: GrantAction,
    resource: GrantResource,
    env: Option<Environment>,
) -> GrantQuery<'static> {
    GrantQuery {
        action,
        resource,
        system_id: None,
        environment: env,
    }
}

fn narrow_staging() -> Vec<Grant> {
    vec![Grant {
        action: GrantAction::View,
        resource: GrantResource::Access,
        systems: SystemScope::All,
        environments: vec![Environment::Staging],
    }]
}

#[test]
fn default_full_member_is_allowed_on_access_without_environment() {
    let q = query(GrantAction::View, GrantResource::Access, None);

    assert!(person_allows(PermissionsMode::DefaultFull, &[], false, &q));
}

#[test]
fn sole_member_is_allowed_on_reports_without_environment_or_system() {
    let q = query(GrantAction::Create, GrantResource::Reports, None);

    assert!(person_allows(PermissionsMode::Custom, &[], true, &q));
}

#[test]
fn custom_member_with_narrow_environment_grant_is_denied_without_environment() {
    let q = query(GrantAction::View, GrantResource::Access, None);

    assert!(!person_allows(
        PermissionsMode::Custom,
        &narrow_staging(),
        false,
        &q
    ));
}

#[test]
fn custom_member_with_narrow_environment_grant_is_allowed_on_that_environment() {
    let q = query(
        GrantAction::View,
        GrantResource::Access,
        Some(Environment::Staging),
    );

    assert!(person_allows(
        PermissionsMode::Custom,
        &narrow_staging(),
        false,
        &q
    ));
}

#[test]
fn full_access_still_refuses_approve_outside_runs() {
    let q = query(
        GrantAction::Approve,
        GrantResource::Flows,
        Some(Environment::Staging),
    );

    assert!(!person_allows(PermissionsMode::DefaultFull, &[], false, &q));
}
