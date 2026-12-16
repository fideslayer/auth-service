use super::{
    support_tests::{app_with_repository, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::workspaces::{
    InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

fn bearer(subject: &str) -> String {
    let mut claims = valid_claims();
    claims["sub"] = json!(subject);
    format!("Bearer {}", token(claims))
}

fn seeded_repository() -> Arc<InMemoryWorkspaceRepository> {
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
        user_id: "auth0|owner".into(),
        role: WorkspaceRole::Owner,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "one".into(),
        user_id: "auth0|member".into(),
        role: WorkspaceRole::Member,
    });
    repository
}

fn put_registry_url(subject: &str, registry_url: Value) -> Request<Body> {
    Request::put("/v1/workspaces/one/registry-url")
        .header("content-type", "application/json")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", bearer(subject))
        .body(Body::from(
            json!({ "registry_url": registry_url }).to_string(),
        ))
        .unwrap()
}

#[tokio::test]
async fn owner_sets_a_canonical_https_registry_url() {
    let repository = seeded_repository();
    let app = app_with_repository(repository.clone());

    let response = app
        .clone()
        .oneshot(put_registry_url(
            "auth0|owner",
            json!("https://registry.example.com/"),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await["registry_url"],
        json!("https://registry.example.com")
    );
    let stored = repository.get_workspace("one").await.unwrap().unwrap();
    assert_eq!(
        stored.registry_url.as_deref(),
        Some("https://registry.example.com")
    );
}

#[tokio::test]
async fn member_cannot_set_the_registry_url() {
    let repository = seeded_repository();
    let app = app_with_repository(repository.clone());

    let response = app
        .clone()
        .oneshot(put_registry_url(
            "auth0|member",
            json!("https://evil.example.com"),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let stored = repository.get_workspace("one").await.unwrap().unwrap();
    assert_eq!(stored.registry_url, None);
}

#[tokio::test]
async fn null_or_empty_clears_the_registry_url_to_the_hosted_default() {
    let repository = seeded_repository();
    let app = app_with_repository(repository.clone());
    app.clone()
        .oneshot(put_registry_url(
            "auth0|owner",
            json!("https://registry.example.com"),
        ))
        .await
        .unwrap();

    for cleared in [json!(null), json!("   ")] {
        let response = app
            .clone()
            .oneshot(put_registry_url("auth0|owner", cleared))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response_body(response).await["registry_url"], json!(null));
    }
}

#[tokio::test]
async fn rejects_urls_that_are_not_plain_https_origins() {
    let repository = seeded_repository();
    let app = app_with_repository(repository.clone());
    let rejected = [
        "http://registry.example.com",
        "registry.example.com",
        "ftp://registry.example.com",
        "https://user:secret@registry.example.com",
        "https://registry.example.com?x=1",
        "https://registry.example.com#top",
        "https://registry.example.com/a/../b",
        "https://registry.example.com/./a",
        "https://registry.example.com\\evil",
        "https://registry.example.com/%2e%2e/admin",
        "https://registry.example.com/a%2Fb",
        "https://",
    ];
    for value in rejected {
        let response = app
            .clone()
            .oneshot(put_registry_url("auth0|owner", json!(value)))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "accepted {value}"
        );
    }
    let stored = repository.get_workspace("one").await.unwrap().unwrap();
    assert_eq!(stored.registry_url, None);
}
