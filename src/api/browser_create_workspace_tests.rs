//! Creating a workspace from the browser: the user's bearer token alone.

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::{
    browser_access_tests::{app, browser},
    support_tests::{response_body, valid_claims},
    tokens_tests::token,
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

#[tokio::test]
async fn suspended_user_cannot_create_a_workspace() {
    let mut claims = valid_claims();
    claims["https://fideslayer.com/account_status"] = json!("suspended");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/v1/workspaces")
        .header(header::AUTHORIZATION, format!("Bearer {}", token(claims)))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "name": "New workspace" }).to_string()))
        .unwrap();
    assert_eq!(
        app().oneshot(request).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn machine_token_cannot_create_a_workspace_without_the_service_key() {
    let mut claims = valid_claims();
    claims["azp"] = json!("machine-client");
    claims["gty"] = json!("client-credentials");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/v1/workspaces")
        .header(header::AUTHORIZATION, format!("Bearer {}", token(claims)))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "name": "New workspace" }).to_string()))
        .unwrap();
    assert_eq!(
        app().oneshot(request).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn malformed_body_gets_a_json_error_body() {
    let mut request = browser(Method::POST, "/v1/workspaces", "auth0|stranger", None);
    request
        .headers_mut()
        .insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    *request.body_mut() = Body::from("{");
    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(response_body(response).await["error"].is_string());
}

#[tokio::test]
async fn body_without_json_content_type_keeps_its_415() {
    let mut request = browser(Method::POST, "/v1/workspaces", "auth0|stranger", None);
    *request.body_mut() = Body::from(json!({ "name": "New workspace" }).to_string());
    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert!(response_body(response).await["hint"].is_string());
}

#[tokio::test]
async fn suspended_user_with_a_bad_body_still_learns_the_account_is_suspended() {
    let mut claims = valid_claims();
    claims["https://fideslayer.com/account_status"] = json!("suspended");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/v1/workspaces")
        .header(header::AUTHORIZATION, format!("Bearer {}", token(claims)))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{"))
        .unwrap();
    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(response_body(response).await["error"], "account suspended");
}
