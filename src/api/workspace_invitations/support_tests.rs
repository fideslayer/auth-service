use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;

use crate::api::{
    support_tests::{valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::workspaces::{
    InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole,
};

pub(super) const OWNER: &str = "auth0|integration";

pub(super) fn repository_with_owned_workspace() -> Arc<InMemoryWorkspaceRepository> {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "workspace_1".into(),
        name: "Workspace 1".into(),
        created_by: OWNER.into(),
        archived_at: None,
        created_at: now,
        updated_at: now,
        registry_url: None,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: OWNER.into(),
        role: WorkspaceRole::Owner,
    });
    repository
}

pub(super) fn bearer(sub: &str, email: &str, verified: bool) -> String {
    let mut claims = valid_claims();
    claims["sub"] = json!(sub);
    claims["email"] = json!(email);
    claims["email_verified"] = json!(verified);
    format!("Bearer {}", token(claims))
}

pub(super) fn post_membership(caller: &str, body: Value) -> Request<Body> {
    Request::post("/v1/workspaces/workspace_1/memberships")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", bearer(caller, "caller@example.com", true))
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

pub(super) fn list_workspaces(sub: &str, email: &str, verified: bool) -> Request<Body> {
    Request::get("/v1/workspaces")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", bearer(sub, email, verified))
        .body(Body::empty())
        .unwrap()
}

pub(super) async fn invite(app: &axum::Router, email: &str) {
    let response = app
        .clone()
        .oneshot(post_membership(
            OWNER,
            json!({"email": email, "role": "member"}),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

pub(super) fn default_workspace_request(sub: &str, email: &str) -> Request<Body> {
    Request::post("/v1/workspaces/default")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", bearer(sub, email, true))
        .body(Body::empty())
        .unwrap()
}
