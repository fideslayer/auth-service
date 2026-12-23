//! Creating a workspace from the browser: the user's bearer token alone.

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::{
    browser_access_tests::{app, browser},
    support_tests::response_body,
};

#[tokio::test]
async fn signed_in_user_creates_a_workspace_with_only_a_bearer_token() {
    let app = app();
    let body = json!({ "name": "New workspace" });
    let created = app
        .clone()
        .oneshot(browser(
            Method::POST,
            "/v1/workspaces",
            "auth0|stranger",
            Some(body.clone()),
        ))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let id = response_body(created).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    // The creator comes from the token, so only that user can read the new workspace.
    let mine = browser(
        Method::GET,
        &format!("/v1/workspaces/{id}"),
        "auth0|stranger",
        None,
    );
    assert_eq!(
        app.clone().oneshot(mine).await.unwrap().status(),
        StatusCode::OK
    );
    let other = browser(
        Method::GET,
        &format!("/v1/workspaces/{id}"),
        "auth0|member",
        None,
    );
    assert_eq!(
        app.clone().oneshot(other).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    let anonymous = Request::builder()
        .method(Method::POST)
        .uri("/v1/workspaces")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    assert_eq!(
        app.oneshot(anonymous).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
}
