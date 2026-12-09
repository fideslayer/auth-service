use super::*;
use crate::authorization::resource::Environment;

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
fn separate_grants_never_merge_into_a_wider_scope() {
    let grant_infra_staging = Grant {
        action: GrantAction::Create,
        resource: GrantResource::Runs,
        systems: SystemScope::Only(vec!["infra".to_string()]),
        environments: vec![Environment::Staging],
    };
    let grant_web_production = Grant {
        action: GrantAction::Create,
        resource: GrantResource::Runs,
        systems: SystemScope::Only(vec!["web".to_string()]),
        environments: vec![Environment::Production],
    };
    let grants = vec![grant_infra_staging, grant_web_production];

    assert!(can(
        &grants,
        GrantAction::Create,
        GrantResource::Runs,
        "infra",
        Environment::Staging
    ));
    assert!(can(
        &grants,
        GrantAction::Create,
        GrantResource::Runs,
        "web",
        Environment::Production
    ));
    assert!(!can(
        &grants,
        GrantAction::Create,
        GrantResource::Runs,
        "infra",
        Environment::Production
    ));
    assert!(!can(
        &grants,
        GrantAction::Create,
        GrantResource::Runs,
        "web",
        Environment::Staging
    ));
}
