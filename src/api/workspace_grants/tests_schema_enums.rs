use crate::{
    api::openapi::ApiDoc,
    authorization::{
        grants::{GrantAction, GrantResource, ALL_ACTIONS, ALL_ENVIRONMENTS, ALL_RESOURCES},
        resource::Environment,
        stored_grant::{action_name, environment_name, resource_name, PrincipalKind},
    },
};

/// The sorted `enum` values of a component schema in the generated `OpenAPI` document.
fn schema_values(name: &str) -> Vec<String> {
    let document = serde_json::to_value(ApiDoc::document()).expect("OpenAPI document");
    let mut values: Vec<String> = document["components"]["schemas"][name]["enum"]
        .as_array()
        .unwrap_or_else(|| panic!("{name} should be an enum schema"))
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    values.sort();
    values
}

fn names<T: Copy>(all: &[T], name: impl Fn(T) -> &'static str) -> Vec<String> {
    let mut names: Vec<String> = all.iter().map(|&item| name(item).to_owned()).collect();
    names.sort();
    names
}

#[test]
fn enum_schemas_list_the_names_the_code_accepts() {
    assert_eq!(
        schema_values("PrincipalKindName"),
        names(
            &[
                PrincipalKind::Person,
                PrincipalKind::Agent,
                PrincipalKind::Key
            ],
            PrincipalKind::as_str
        )
    );
    assert_eq!(
        schema_values("ActionName"),
        names(&ALL_ACTIONS, |a: GrantAction| action_name(a))
    );
    assert_eq!(
        schema_values("ResourceTypeName"),
        names(&ALL_RESOURCES, |r: GrantResource| resource_name(r))
    );
    assert_eq!(
        schema_values("EnvironmentName"),
        names(&ALL_ENVIRONMENTS, |e: Environment| environment_name(e))
    );
}
