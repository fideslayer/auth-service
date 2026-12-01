use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{openapi::ApiDoc, support_tests::app};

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
fn github_actions_verify_documents_the_unauthorized_response() {
    let document = serde_json::to_value(ApiDoc::document()).expect("OpenAPI document");

    assert!(
        document["paths"]["/v1/github-actions/verify"]["post"]["responses"]
            .get("401")
            .is_some()
    );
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

#[tokio::test]
async fn router_serves_the_openapi_document_and_swagger_ui() {
    let document_response = app()
        .oneshot(
            Request::get("/api-doc/openapi.json")
                .body(Body::empty())
                .expect("OpenAPI document request"),
        )
        .await
        .expect("OpenAPI document response");
    assert_eq!(document_response.status(), StatusCode::OK);
    let document = to_bytes(document_response.into_body(), usize::MAX)
        .await
        .expect("OpenAPI document body");
    let served: serde_json::Value =
        serde_json::from_slice(&document).expect("served OpenAPI document should be JSON");
    assert_eq!(
        served,
        serde_json::to_value(ApiDoc::document()).expect("OpenAPI document")
    );

    let swagger_response = app()
        .oneshot(
            Request::get("/swagger-ui/")
                .body(Body::empty())
                .expect("Swagger UI request"),
        )
        .await
        .expect("Swagger UI response");
    assert_eq!(swagger_response.status(), StatusCode::OK);
}
