use crate::api::workspace_grants::tests_support::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::{
    api::openapi::ApiDoc,
    authorization::{
        grants::{GrantAction, GrantResource, ALL_ACTIONS, ALL_ENVIRONMENTS, ALL_RESOURCES},
        resource::Environment,
        stored_grant::{action_name, environment_name, resource_name, PrincipalKind},
    },
};

#[tokio::test]
async fn a_principal_id_is_limited_to_256_characters_not_bytes() {
    let app = app();
    let fits = "é".repeat(256);
    let (status, _) = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", &fits, "view")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let too_long = "é".repeat(257);
    let (status, _) = call(
        &app,
        Method::POST,
        GRANTS,
        "auth0|owner",
        Some(grant("key", &too_long, "view")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn system_ids_are_trimmed_and_environments_do_not_repeat() {
    let app = app();
    let mut row = grant("key", "key|sys", "view");
    row["systems"] = json!([" sys-1 "]);
    let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(row)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["grants"][0]["systems"], json!(["sys-1"]));
    let mut repeated = grant("key", "key|env", "view");
    repeated["environments"] = json!(["staging", "staging"]);
    let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(repeated)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn repeated_system_ids_are_stored_once_after_trimming() {
    let app = app();
    let mut row = grant("key", "key|dup", "view");
    row["systems"] = json!([" sys-1", "sys-1 ", "sys-2"]);
    let (status, _) = call(&app, Method::POST, GRANTS, "auth0|owner", Some(row)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, listed) = call(&app, Method::GET, GRANTS, "auth0|owner", None).await;
    assert_eq!(listed["grants"][0]["systems"], json!(["sys-1", "sys-2"]));
}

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
        schema_values("Environment"),
        names(&ALL_ENVIRONMENTS, |e: Environment| environment_name(e))
    );
}
