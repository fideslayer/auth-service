use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{
    openapi::ApiDoc,
    support_tests::{app, response_body},
};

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

#[test]
fn every_error_answer_in_the_contract_has_the_error_schema() {
    let document = serde_json::to_value(ApiDoc::document()).expect("OpenAPI document");

    for (path, item) in document["paths"].as_object().expect("paths") {
        for (method, operation) in item.as_object().expect("path item") {
            let responses = operation["responses"].as_object().expect("responses");
            assert!(responses.contains_key("default"), "{method} {path}");
            for (status, response) in responses {
                if !status.starts_with('2') {
                    assert_eq!(
                        response["content"]["application/json"]["schema"]["$ref"],
                        "#/components/schemas/ErrorResponse",
                        "{method} {path} {status}"
                    );
                }
            }
        }
    }
}

#[tokio::test]
async fn framework_error_answers_match_the_documented_error_schema() {
    for (method, path, body, status, code) in [
        ("POST", "/v1/authorize", "{", 400, "bad_request"),
        ("POST", "/v1/authorize", "{}", 422, "invalid_request"),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .body(Body::from(body))
            .expect("request");
        let response = app().oneshot(request).await.expect("response");
        assert_eq!(response.status().as_u16(), status, "{method} {path}");
        let answer = response_body(response).await;
        assert_eq!(answer["code"], code, "{method} {path}");
        assert!(!answer["error"].as_str().expect("error text").is_empty());
    }
}

#[tokio::test]
async fn unknown_routes_and_wrong_methods_keep_their_empty_answers() {
    for (path, status) in [("/no-such-route", 404), ("/v1/authorize", 405)] {
        let request = Request::get(path).body(Body::empty()).expect("request");
        let response = app().oneshot(request).await.expect("response");
        assert_eq!(response.status().as_u16(), status, "{path}");
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        assert!(body.is_empty(), "{path}");
    }
}
