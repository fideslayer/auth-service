use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tower::ServiceExt;

use super::{
    router,
    support_tests::{request_with_service_key, response_body, settings, valid_claims},
    tokens_tests::token,
};
use crate::workspaces::{InMemoryWorkspaceRepository, Workspace};

async fn check() -> Json<Value> {
    Json(json!({"allowed": true}))
}

async fn read() -> Json<Value> {
    Json(json!({
        "tuples": [
            {"key": {"user": "user:61646d696e", "relation": "owner", "object": "workspace:776f726b7370616365"}},
            {"key": {"user": "user:6d656d626572", "relation": "edit", "object": "workspace:776f726b7370616365"}}
        ]
    }))
}

async fn write(
    State(calls): State<Arc<std::sync::Mutex<Vec<Value>>>>,
    Json(body): Json<Value>,
) -> Json<Value> {
    calls.lock().expect("calls lock").push(body);
    Json(json!({}))
}

async fn app() -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fga = Router::new()
        .route("/stores/store/check", post(check))
        .route("/stores/store/read", get(read))
        .route("/stores/store/write", post(write))
        .with_state(calls.clone());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind fake fga");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    tokio::spawn(async move { axum::serve(listener, fga).await.expect("serve fake fga") });
    let mut configured = settings();
    configured.openfga_api_url = Some(url);
    configured.openfga_store_id = Some("store".into());
    configured.openfga_authorization_model_id = Some("model".into());
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = chrono::Utc::now();
    repository.seed_workspace(Workspace {
        id: "workspace".into(),
        name: "Workspace".into(),
        created_by: "admin".into(),
        archived_at: None,
        created_at: now,
        updated_at: now,
    });
    (
        router(Arc::new(configured), reqwest::Client::new(), repository),
        calls,
    )
}

#[tokio::test]
async fn workspace_access_grants_are_listed_as_permissions_not_roles() {
    let (app, _) = app().await;
    let response = app
        .oneshot(request_with_service_key(
            Request::get("/v1/workspaces/workspace/access-grants")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body["grants"][0]["user_id"], "admin");
    assert_eq!(body["grants"][0]["permissions"], json!(["manage_access"]));
    assert_eq!(body["grants"][1]["permissions"], json!(["edit"]));
}

#[tokio::test]
async fn replacing_a_workspace_access_grant_writes_requested_permission_relations() {
    let (app, calls) = app().await;
    let response = app
        .oneshot(request_with_service_key(
            Request::put("/v1/workspaces/workspace/access-grants/member")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"permissions":["edit","view"]}"#))
                .expect("request"),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await["permissions"],
        json!(["edit", "view"])
    );
    let call = calls.lock().expect("calls lock").pop().expect("write call");
    assert_eq!(call["writes"]["tuple_keys"][0]["relation"], "edit");
    assert_eq!(call["writes"]["tuple_keys"][1]["relation"], "view");
    assert_eq!(
        call["deletes"]["tuple_keys"][0]["relation"],
        "manage_access"
    );
}
