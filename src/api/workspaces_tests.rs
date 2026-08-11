use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    routing::post,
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

async fn fga_list_objects(
    State(calls): State<Arc<std::sync::Mutex<Vec<Value>>>>,
    Json(body): Json<Value>,
) -> Json<Value> {
    calls.lock().expect("calls lock").push(body);
    Json(json!({"objects": ["workspace:6667615f66726f6d5f666761"]}))
}
async fn fga_write(
    State(calls): State<Arc<std::sync::Mutex<Vec<Value>>>>,
    Json(body): Json<Value>,
) -> Json<Value> {
    calls.lock().expect("calls lock").push(body);
    Json(json!({}))
}

async fn app_with_fga() -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fga = Router::new()
        .route("/stores/store/list-objects", post(fga_list_objects))
        .route("/stores/store/write", post(fga_write))
        .with_state(calls.clone());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind fake OpenFGA");
    let url = format!("http://{}", listener.local_addr().expect("fake address"));
    tokio::spawn(async move {
        axum::serve(listener, fga)
            .await
            .expect("serve fake OpenFGA")
    });
    let mut configured = settings();
    configured.openfga_api_url = Some(url);
    configured.openfga_store_id = Some("store".into());
    configured.openfga_authorization_model_id = Some("model".into());
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = chrono::Utc::now();
    repository.seed_workspace(Workspace {
        id: "fga_from_fga".into(),
        name: "FGA workspace".into(),
        created_by: "other".into(),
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
async fn workspace_list_uses_openfga_list_objects_not_the_token_workspace_claim() {
    let (app, calls) = app_with_fga().await;
    let response = app
        .oneshot(request_with_service_key(
            Request::get("/v1/workspaces")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await[0]["id"], "fga_from_fga");
    let calls = calls.lock().expect("calls lock");
    assert_eq!(calls[0]["relation"], "member");
    assert_eq!(calls[0]["user"], "user:61757468307c696e746567726174696f6e");
}

#[tokio::test]
async fn default_workspace_provisioning_is_idempotent_and_replays_the_owner_tuple_write() {
    let (app, calls) = app_with_fga().await;
    let token = token(valid_claims());
    let first = app
        .clone()
        .oneshot(request_with_service_key(
            Request::post("/v1/workspaces/default")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("first");
    let first_body = response_body(first).await;
    assert_eq!(first_body["created"], true);
    let second = app
        .oneshot(request_with_service_key(
            Request::post("/v1/workspaces/default")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("second");
    let second_body = response_body(second).await;
    assert_eq!(second_body["created"], false);
    assert_eq!(
        first_body["workspace"]["id"],
        second_body["workspace"]["id"]
    );
    assert_eq!(
        calls
            .lock()
            .expect("calls lock")
            .iter()
            .filter(|call| call.get("writes").is_some())
            .count(),
        2
    );
}
