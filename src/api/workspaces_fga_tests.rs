use std::sync::Arc;

use axum::{extract::State, routing::post, Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::{router, support_tests::settings};
use crate::{
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace},
};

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

async fn fga_check() -> Json<Value> {
    Json(json!({"allowed": true}))
}

async fn fga_list_objects_after_provisioning(
    State(calls): State<Arc<std::sync::Mutex<Vec<Value>>>>,
    Json(body): Json<Value>,
) -> Json<Value> {
    let mut calls = calls.lock().expect("calls lock");
    calls.push(body);
    let objects = calls
        .iter()
        .filter_map(|call| call.pointer("/writes/tuple_keys/0/object"))
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    Json(json!({"objects": objects}))
}

pub(super) async fn app_with_fga() -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    app_with_fga_with_archived_at(None).await
}

pub(super) async fn app_with_archived_fga_membership() -> (Router, Arc<std::sync::Mutex<Vec<Value>>>)
{
    app_with_fga_with_archived_at(Some(chrono::Utc::now())).await
}

async fn app_with_fga_with_archived_at(
    archived_at: Option<chrono::DateTime<chrono::Utc>>,
) -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fga = Router::new()
        .route("/stores/store/check", post(fga_check))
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
        archived_at,
        created_at: now,
        updated_at: now,
    });
    (
        router(
            Arc::new(configured),
            reqwest::Client::new(),
            repository,
            Arc::new(InMemoryUserCapabilityRepository::default()),
        ),
        calls,
    )
}

pub(super) async fn app_with_empty_fga_memberships() -> (Router, Arc<std::sync::Mutex<Vec<Value>>>)
{
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fga = Router::new()
        .route(
            "/stores/store/list-objects",
            post(fga_list_objects_after_provisioning),
        )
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
    (
        router(
            Arc::new(configured),
            reqwest::Client::new(),
            Arc::new(InMemoryWorkspaceRepository::new()),
            Arc::new(InMemoryUserCapabilityRepository::default()),
        ),
        calls,
    )
}
