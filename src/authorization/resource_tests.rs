use super::ResourceAttributes;

#[test]
fn rejects_unknown_classification_at_json_boundary() {
    let result = serde_json::from_str::<ResourceAttributes>(
        r#"{"resource_type":"flow","resource_id":"flow_1","workspace_id":"workspace_1","classification":"top_secret"}"#,
    );

    assert!(result.is_err());
}
