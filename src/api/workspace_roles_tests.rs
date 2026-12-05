use super::support_tests::{app_with_seeded_memberships, response_body, SERVICE_KEY};
use crate::workspaces::WorkspaceRole;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

fn roles_request(service_key: Option<&str>, user_id: &str) -> Request<Body> {
    let mut request =
        Request::post("/v1/workspace-roles").header("content-type", "application/json");
    if let Some(key) = service_key {
        request = request.header("x-auth-service-key", key);
    }
    request
        .body(Body::from(json!({"user_id": user_id}).to_string()))
        .unwrap()
}

#[tokio::test]
async fn workspace_roles_rejects_missing_or_wrong_service_key() {
    let app =
        app_with_seeded_memberships(&["one"], &[("one", "auth0|owner", WorkspaceRole::Owner)]);
    for key in [None, Some("wrong-key")] {
        let response = app
            .clone()
            .oneshot(roles_request(key, "auth0|owner"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn workspace_roles_returns_the_role_per_active_membership() {
    let app = app_with_seeded_memberships(
        &["one", "two", "stranger_only"],
        &[
            ("one", "auth0|user", WorkspaceRole::Owner),
            ("two", "auth0|user", WorkspaceRole::Member),
            ("stranger_only", "auth0|other", WorkspaceRole::Owner),
        ],
    );

    let response = app
        .clone()
        .oneshot(roles_request(Some(SERVICE_KEY), "auth0|user"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"workspace_roles": {"one": "owner", "two": "member"}})
    );

    let response = app
        .oneshot(roles_request(Some(SERVICE_KEY), "auth0|nobody"))
        .await
        .unwrap();
    assert_eq!(
        response_body(response).await,
        json!({"workspace_roles": {}})
    );
}
