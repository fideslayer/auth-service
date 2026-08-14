use super::openapi::ApiDoc;

#[test]
fn checked_in_openapi_artifact_matches_the_generated_contract() {
    let artifact = std::fs::read_to_string("openapi.json")
        .expect("openapi.json should be generated and checked in");
    let checked_in: serde_json::Value =
        serde_json::from_str(&artifact).expect("openapi.json should contain valid JSON");
    let generated = serde_json::to_value(ApiDoc::document())
        .expect("generated OpenAPI document should serialize to JSON");

    assert_eq!(checked_in, generated);
}

#[test]
fn archive_workspace_documents_the_last_active_workspace_conflict() {
    let document = serde_json::to_value(ApiDoc::document()).expect("OpenAPI document");

    assert!(
        document["paths"]["/v1/workspaces/{workspace_id}/archive"]["post"]["responses"]
            .get("409")
            .is_some()
    );
}
