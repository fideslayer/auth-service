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
fn invitation_operations_require_the_registry_service_key_and_user_bearer_token_together() {
    let document = serde_json::to_value(ApiDoc::document()).expect("serialize OpenAPI document");
    for (path, operation) in [
        ("/v1/workspaces/{workspace_id}/invitations", "get"),
        ("/v1/workspaces/{workspace_id}/invitations", "post"),
        (
            "/v1/workspaces/{workspace_id}/invitations/{invitation_id}",
            "delete",
        ),
        ("/v1/workspace-invitations/{invitation_id}/accept", "post"),
    ] {
        let operation = &document["paths"][path][operation];
        assert_eq!(
            operation["security"],
            serde_json::json!([{ "service_key": [], "bearer_auth": [] }]),
            "{operation} must require both Registry's service key and the user bearer token"
        );
        assert!(
            operation["responses"].get("401").is_some(),
            "{operation} must document unauthenticated calls"
        );
    }
}
