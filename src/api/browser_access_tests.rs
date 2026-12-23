//! Browser calls: the user's bearer token alone, no service key.

use std::sync::Arc;

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;

use super::{
    support_tests::{response_body, settings, valid_claims},
    tokens_tests::token,
};
use crate::{
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole},
};

const WEB_ORIGIN: &str = "https://app.example.test";

fn app() -> axum::Router {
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
    for (user, role) in [
        ("auth0|owner", WorkspaceRole::Owner),
        ("auth0|member", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "one".into(),
            user_id: user.into(),
            role,
        });
    }
    super::router(
        Arc::new(settings()),
        reqwest::Client::new(),
        repository,
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

fn browser(method: Method, uri: &str, subject: &str, body: Option<Value>) -> Request<Body> {
    let mut claims = valid_claims();
    claims["sub"] = json!(subject);
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {}", token(claims)));
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    }
    .unwrap()
}

#[tokio::test]
async fn member_reads_a_workspace_with_only_a_bearer_token() {
    let request = browser(Method::GET, "/v1/workspaces/one", "auth0|member", None);
    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await["id"], json!("one"));
}

#[tokio::test]
async fn non_member_is_refused_with_only_a_bearer_token() {
    let request = browser(Method::GET, "/v1/workspaces/one", "auth0|stranger", None);
    let response = app().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn only_the_owner_sets_registry_url_with_a_bearer_token() {
    let app = app();
    let body = json!({ "registry_url": "https://registry.customer.example" });
    let put = |subject: &str| {
        browser(
            Method::PUT,
            "/v1/workspaces/one/registry-url",
            subject,
            Some(body.clone()),
        )
    };
    let member = app.clone().oneshot(put("auth0|member")).await.unwrap();
    assert_eq!(member.status(), StatusCode::FORBIDDEN);
    let owner = app.oneshot(put("auth0|owner")).await.unwrap();
    assert_eq!(owner.status(), StatusCode::OK);
}

#[tokio::test]
async fn cors_preflight_allows_only_the_configured_web_origin() {
    // The allow-list is read when the router is built, so set it first.
    std::env::set_var(
        "WEB_CORS_ALLOWED_ORIGINS",
        format!("{WEB_ORIGIN}, https://other.example.test"),
    );
    let app = app();
    std::env::remove_var("WEB_CORS_ALLOWED_ORIGINS");

    let preflight = |origin: &str| {
        Request::builder()
            .method(Method::OPTIONS)
            .uri("/v1/workspaces/one/registry-url")
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "PUT")
            .header(
                header::ACCESS_CONTROL_REQUEST_HEADERS,
                "authorization,content-type",
            )
            .body(Body::empty())
            .unwrap()
    };
    let allowed = app.clone().oneshot(preflight(WEB_ORIGIN)).await.unwrap();
    assert!(allowed.status().is_success());
    assert_eq!(
        allowed
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap(),
        WEB_ORIGIN
    );
    let refused = app
        .oneshot(preflight("https://evil.example.test"))
        .await
        .unwrap();
    assert!(refused
        .headers()
        .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
        .is_none());
}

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
