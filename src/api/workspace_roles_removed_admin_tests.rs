use super::{
    support_tests::{app_with_repository, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
    workspace_roles_tests::roles_request,
};
use crate::workspaces::{
    InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

// The token still carries the owner claim after the membership is removed.
fn stale_admin_token() -> String {
    let mut claims = valid_claims();
    claims["sub"] = json!("auth0|admin");
    claims["https://fideslayer.com/workspace_roles"] = json!({"one": "owner"});
    token(claims)
}

fn rename_request(bearer: &str) -> Request<Body> {
    Request::patch("/v1/workspaces/one")
        .header("content-type", "application/json")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {bearer}"))
        .body(Body::from(json!({"name": "Renamed"}).to_string()))
        .unwrap()
}

#[tokio::test]
async fn workspace_roles_database_check_drops_a_removed_admin() {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "one".into(),
        name: "Workspace one".into(),
        created_by: "auth0|owner".into(),
        archived_at: None,
        created_at: now,
        updated_at: now,
        registry_url: None,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "one".into(),
        user_id: "auth0|admin".into(),
        role: WorkspaceRole::Owner,
    });
    let app = app_with_repository(repository.clone());
    let stale_token = stale_admin_token();

    // While the membership exists, the lookup returns the owner role that a token claim would carry.
    let response = app
        .clone()
        .oneshot(roles_request(Some(SERVICE_KEY), "auth0|admin"))
        .await
        .unwrap();
    assert_eq!(
        response_body(response).await,
        json!({"workspace_roles": {"one": "owner"}})
    );

    // While the membership exists, a write with the same token succeeds.
    let response = app
        .clone()
        .oneshot(rename_request(&stale_token))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    repository
        .delete_membership("one", "auth0|admin")
        .await
        .unwrap();

    // The stale claim still says owner, but writes read the membership lookup, so the write is refused.
    let response = app
        .clone()
        .oneshot(rename_request(&stale_token))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let response = app
        .oneshot(roles_request(Some(SERVICE_KEY), "auth0|admin"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"workspace_roles": {}})
    );
}
