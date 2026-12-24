use std::sync::Arc;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;

use crate::{
    api::{
        support_tests::{response_body, settings, valid_claims, SERVICE_KEY},
        tokens_tests::token,
    },
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole},
};

pub(super) fn app() -> axum::Router {
    seeded_app(None)
}

/// The same workspace, archived: the owner routes answer not found.
pub(super) fn archived_app() -> axum::Router {
    seeded_app(Some(jiff::Timestamp::now()))
}

fn seeded_app(archived_at: Option<jiff::Timestamp>) -> axum::Router {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "one".into(),
        name: "one".into(),
        created_by: "auth0|owner".into(),
        archived_at,
        created_at: now,
        updated_at: now,
        registry_url: None,
    });
    for (user, role) in [
        ("auth0|owner", WorkspaceRole::Owner),
        ("auth0|maya", WorkspaceRole::Member),
        ("auth0|other", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "one".into(),
            user_id: user.into(),
            role,
        });
    }
    crate::api::router(
        Arc::new(settings()),
        reqwest::Client::new(),
        repository,
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

pub(super) async fn call(
    app: &axum::Router,
    method: Method,
    uri: &str,
    subject: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut claims = valid_claims();
    claims["sub"] = json!(subject);
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {}", token(claims)))
        .header("x-auth-service-key", SERVICE_KEY);
    let body = match body {
        Some(value) => {
            request = request.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = if status == StatusCode::NO_CONTENT {
        Value::Null
    } else {
        response_body(response).await
    };
    (status, bytes)
}

pub(super) fn grant(kind: &str, id: &str, action: &str) -> Value {
    json!({"principal_kind": kind, "principal_id": id, "action": action,
        "resource_type": "runs", "environments": ["staging"]})
}

pub(super) async fn allowed(app: &axum::Router, subject: &str, action: &str) -> bool {
    let (_, body) = call(
        app,
        Method::POST,
        "/v1/authorize",
        subject,
        Some(
            json!({"action": action, "resource": {"resource_type": "run",
            "resource_id": "r", "workspace_id": "one", "environment": "staging"}}),
        ),
    )
    .await;
    body["allow"].as_bool().unwrap()
}

pub(super) const GRANTS: &str = "/v1/workspaces/one/grants";
