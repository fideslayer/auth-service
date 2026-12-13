use super::support_tests::{app_with_seeded_memberships, response_body, SERVICE_KEY};
use crate::workspaces::WorkspaceRole;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

pub(super) fn roles_request(service_key: Option<&str>, user_id: &str) -> Request<Body> {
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
async fn workspace_roles_checks_the_service_key_before_the_body() {
    let app = app_with_seeded_memberships(&["one"], &[]);
    for body in ["not json", "{}"] {
        let request = Request::post("/v1/workspace-roles")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
    let request = Request::post("/v1/workspace-roles")
        .header("x-auth-service-key", SERVICE_KEY)
        .body(Body::from("not json"))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
async fn workspace_roles_checks_the_key_before_parsing_the_body() {
    let app = app_with_seeded_memberships(&["one"], &[]);
    let request = Request::post("/v1/workspace-roles")
        .header("content-type", "application/json")
        .body(Body::from("not json"))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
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
