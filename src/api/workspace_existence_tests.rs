use super::support_tests::{app_with_repository, response_body, SERVICE_KEY};
use super::workspace_access_api_tests::seed_workspace;
use crate::workspaces::{InMemoryWorkspaceRepository, Workspace};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

async fn ask(app: &axum::Router, key: Option<&str>, body: Value) -> axum::response::Response {
    let mut request = Request::post("/v1/service/workspaces/existence")
        .header("content-type", "application/json");
    if let Some(key) = key {
        request = request.header("x-auth-service-key", key);
    }
    app.clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap()
}

fn app_with_workspaces() -> axum::Router {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "live");
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "archived".into(),
        name: "archived".into(),
        created_by: "auth0|owner".into(),
        archived_at: Some(now),
        created_at: now,
        updated_at: now,
        registry_url: None,
    });
    app_with_repository(repository)
}

#[tokio::test]
async fn a_missing_or_wrong_service_key_gets_401() {
    let app = app_with_workspaces();
    for key in [None, Some("wrong-key")] {
        let response = ask(&app, key, json!({"workspace_ids": ["live"]})).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn live_archived_and_deleted_workspaces_are_told_apart_in_request_order() {
    let app = app_with_workspaces();
    let response = ask(
        &app,
        Some(SERVICE_KEY),
        json!({"workspace_ids": ["gone", "live", "archived"]}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"workspaces": [
            {"workspace_id": "gone", "exists": false},
            {"workspace_id": "live", "exists": true},
            {"workspace_id": "archived", "exists": true},
        ]})
    );
}

#[tokio::test]
async fn a_repeated_id_gets_one_entry() {
    let app = app_with_workspaces();
    let response = ask(
        &app,
        Some(SERVICE_KEY),
        json!({"workspace_ids": ["live", "live", "gone", "live"]}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"workspaces": [
            {"workspace_id": "live", "exists": true},
            {"workspace_id": "gone", "exists": false},
        ]})
    );
}

#[tokio::test]
async fn no_ids_and_too_many_ids_get_400() {
    let app = app_with_workspaces();
    let too_many: Vec<String> = (0..501).map(|index| format!("workspace-{index}")).collect();
    for ids in [json!([]), json!(too_many)] {
        let response = ask(&app, Some(SERVICE_KEY), json!({"workspace_ids": ids})).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
    let at_the_limit: Vec<String> = (0..500).map(|index| format!("workspace-{index}")).collect();
    let response = ask(
        &app,
        Some(SERVICE_KEY),
        json!({"workspace_ids": at_the_limit}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}
