use super::ResourceAttributes;

#[test]
fn rejects_unknown_classification_at_json_boundary() {
    let result = serde_json::from_str::<ResourceAttributes>(
        r#"{"resource_type":"flow","resource_id":"flow_1","workspace_id":"workspace_1","classification":"top_secret"}"#,
    );

    assert!(result.is_err());
}

#[test]
fn accepts_legacy_resources_without_optional_policy_attributes() {
    let resource = serde_json::from_str::<ResourceAttributes>(
        r#"{"resource_type":"flow","resource_id":"flow_1","workspace_id":"workspace_1"}"#,
    )
    .expect("legacy resource attributes should deserialize");

    assert!(resource.classification.is_none());
    assert!(resource.environment.is_none());
}
