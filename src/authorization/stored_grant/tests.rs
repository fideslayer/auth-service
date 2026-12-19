use super::*;
use crate::authorization::grants::{ALL_ACTIONS, ALL_ENVIRONMENTS, ALL_RESOURCES};

// The names are the values of the CHECK constraints of `workspace_grants`.
#[test]
fn names_match_the_database_constraints() {
    let actions: Vec<_> = ALL_ACTIONS.into_iter().map(action_name).collect();
    assert_eq!(actions, ["view", "create", "edit", "delete", "approve"]);
    let environments: Vec<_> = ALL_ENVIRONMENTS.into_iter().map(environment_name).collect();
    assert_eq!(environments, ["staging", "preview", "production"]);
    let resources: Vec<_> = ALL_RESOURCES.into_iter().map(resource_name).collect();
    assert_eq!(resources, ["runs", "flows", "systems", "reports", "access"]);
}

#[test]
fn resource_names_parse_back_as_the_same_resource() {
    for resource in ALL_RESOURCES {
        assert_eq!(
            GrantResource::from_resource_type(resource_name(resource)),
            Some(resource)
        );
    }
}
