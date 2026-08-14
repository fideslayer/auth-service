use std::sync::Arc;

use axum::{extract::State, routing::post, Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::{router, support_tests::settings};
use crate::{
    user_capabilities::InMemoryUserCapabilityRepository, workspaces::InMemoryWorkspaceRepository,
};

#[derive(Clone)]
struct FakeOpenFga {
    calls: Arc<std::sync::Mutex<Vec<Value>>>,
    workspace_objects: Vec<String>,
}

async fn workspace_memberships(State(fga): State<FakeOpenFga>) -> Json<Value> {
    Json(json!({"objects": fga.workspace_objects}))
}

async fn record_workspace_assignment(
    State(fga): State<FakeOpenFga>,
    Json(body): Json<Value>,
) -> Json<Value> {
    fga.calls.lock().expect("calls lock").push(body);
    Json(json!({}))
}

pub(super) async fn app_with_workspace_memberships(
    workspace_objects: &[&str],
) -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    if workspace_objects.contains(&"workspace:776f726b73706163655f31") {
        let now = chrono::Utc::now();
        repository.seed_workspace(crate::workspaces::Workspace {
            id: "workspace_1".into(),
            name: "Workspace 1".into(),
            created_by: "auth0|integration".into(),
            archived_at: None,
            created_at: now,
            updated_at: now,
        });
    }
    app_with_workspace_memberships_and_repository(workspace_objects, repository).await
}

pub(super) async fn app_with_archived_workspace_membership(
) -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = chrono::Utc::now();
    repository.seed_workspace(crate::workspaces::Workspace {
        id: "workspace_1".into(),
        name: "Archived workspace".into(),
        created_by: "auth0|integration".into(),
        archived_at: Some(now),
        created_at: now,
        updated_at: now,
    });
    app_with_workspace_memberships_and_repository(&["workspace:776f726b73706163655f31"], repository)
        .await
}

async fn app_with_workspace_memberships_and_repository(
    workspace_objects: &[&str],
    repository: Arc<InMemoryWorkspaceRepository>,
) -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fga_state = FakeOpenFga {
        calls: calls.clone(),
        workspace_objects: workspace_objects
            .iter()
            .map(|value| (*value).into())
            .collect(),
    };
    let fga = Router::new()
        .route("/stores/store/list-objects", post(workspace_memberships))
        .route("/stores/store/write", post(record_workspace_assignment))
        .with_state(fga_state);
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
            repository,
            Arc::new(InMemoryUserCapabilityRepository::default()),
        ),
        calls,
    )
}

pub(super) async fn app_with_empty_workspace_memberships(
) -> (Router, Arc<std::sync::Mutex<Vec<Value>>>) {
    app_with_workspace_memberships(&[]).await
}
