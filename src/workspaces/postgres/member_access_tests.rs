use super::*;

fn row(
    action: &str,
    resource: &str,
    systems: serde_json::Value,
    environments: serde_json::Value,
) -> GrantRow {
    GrantRow {
        action: action.into(),
        resource_type: resource.into(),
        systems,
        environments,
    }
}

#[test]
fn unknown_stored_mode_is_an_error() {
    assert!(mode_from_db("default_full").is_ok());
    assert!(mode_from_db("custom").is_ok());
    assert!(mode_from_db("everything").is_err());
}

#[test]
fn stored_row_converts_to_a_grant() {
    let grant = grant_from_row(row(
        "view",
        "runs",
        serde_json::json!("*"),
        serde_json::json!(["staging"]),
    ))
    .expect("grant");

    assert_eq!(grant.action, GrantAction::View);
    assert_eq!(grant.resource, GrantResource::Runs);
    assert_eq!(grant.systems, SystemScope::All);
    assert_eq!(grant.environments, vec![Environment::Staging]);
}

#[test]
fn unknown_action_resource_or_scope_fails_the_row() {
    let staging = serde_json::json!(["staging"]);
    assert!(grant_from_row(row(
        "widen",
        "runs",
        serde_json::json!("*"),
        staging.clone()
    ))
    .is_err());
    assert!(grant_from_row(row(
        "view",
        "widgets",
        serde_json::json!("*"),
        staging.clone()
    ))
    .is_err());
    assert!(grant_from_row(row("view", "runs", serde_json::json!([1]), staging.clone())).is_err());
    assert!(grant_from_row(row(
        "view",
        "runs",
        serde_json::json!("*"),
        serde_json::json!(["dev"])
    ))
    .is_err());
    assert!(grant_from_row(row(
        "view",
        "runs",
        serde_json::json!("*"),
        serde_json::json!("staging")
    ))
    .is_err());
}
