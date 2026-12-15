use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;

use super::{
    support_tests::{app_with_repository, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::workspaces::{
    InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};

const OWNER: &str = "auth0|integration";

fn repository_with_owned_workspace() -> Arc<InMemoryWorkspaceRepository> {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "workspace_1".into(),
        name: "Workspace 1".into(),
        created_by: OWNER.into(),
        archived_at: None,
        created_at: now,
        updated_at: now,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: OWNER.into(),
        role: WorkspaceRole::Owner,
    });
    repository
}

fn bearer(sub: &str, email: &str, verified: bool) -> String {
    let mut claims = valid_claims();
    claims["sub"] = json!(sub);
    claims["email"] = json!(email);
    claims["email_verified"] = json!(verified);
    format!("Bearer {}", token(claims))
}

fn post_membership(caller: &str, body: Value) -> Request<Body> {
    Request::post("/v1/workspaces/workspace_1/memberships")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", bearer(caller, "caller@example.com", true))
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn list_workspaces(sub: &str, email: &str, verified: bool) -> Request<Body> {
    Request::get("/v1/workspaces")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", bearer(sub, email, verified))
        .body(Body::empty())
        .unwrap()
}

async fn invite(app: &axum::Router, email: &str) {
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

#[tokio::test]
async fn owner_invite_by_email_returns_a_normalized_pending_invitation() {
    let app = app_with_repository(repository_with_owned_workspace());

    let response = app
        .oneshot(post_membership(
            OWNER,
            json!({"email": "  Invitee@Example.COM ", "role": "member"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({
            "workspace_id": "workspace_1",
            "email": "invitee@example.com",
            "role": "member",
            "status": "pending"
        })
    );
}

#[tokio::test]
async fn non_owner_cannot_invite_by_email() {
    let repository = repository_with_owned_workspace();
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: "auth0|member".into(),
        role: WorkspaceRole::Member,
    });
    let app = app_with_repository(repository);

    let response = app
        .oneshot(post_membership(
            "auth0|member",
            json!({"email": "invitee@example.com", "role": "member"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn create_membership_rejects_both_neither_blank_and_invalid_email_bodies() {
    let app = app_with_repository(repository_with_owned_workspace());
    for body in [
        json!({"user_id": "auth0|x", "email": "x@example.com", "role": "member"}),
        json!({"role": "member"}),
        json!({"user_id": " ", "email": "", "role": "member"}),
        json!({"email": "not-an-email", "role": "member"}),
        json!({"email": "@example.com", "role": "member"}),
    ] {
        let response = app
            .clone()
            .oneshot(post_membership(OWNER, body.clone()))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
    }
}

#[tokio::test]
async fn user_id_membership_still_adds_the_member_directly() {
    let app = app_with_repository(repository_with_owned_workspace());

    let response = app
        .oneshot(post_membership(
            OWNER,
            json!({"user_id": "auth0|direct", "role": "member"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"workspace_id": "workspace_1", "user_id": "auth0|direct", "role": "member"})
    );
}

#[tokio::test]
async fn verified_login_claims_the_invitation_and_consumes_it() {
    let repository = repository_with_owned_workspace();
    let app = app_with_repository(repository.clone());
    invite(&app, "invitee@example.com").await;

    let response = app
        .clone()
        .oneshot(list_workspaces("auth0|new", "Invitee@Example.com", true))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["id"], "workspace_1");
    assert_eq!(
        repository
            .get_membership("workspace_1", "auth0|new")
            .await
            .unwrap()
            .unwrap()
            .role,
        WorkspaceRole::Member
    );

    // With the membership gone, a second login finds no invitation and provisions a default.
    repository
        .delete_membership("workspace_1", "auth0|new")
        .await
        .unwrap();
    let body = response_body(
        app.oneshot(list_workspaces("auth0|new", "invitee@example.com", true))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(body[0]["name"], "My workspace");
}

#[tokio::test]
async fn invited_new_user_lands_only_in_the_invited_workspace() {
    let app = app_with_repository(repository_with_owned_workspace());
    invite(&app, "newcomer@example.com").await;

    let response = app
        .oneshot(list_workspaces(
            "auth0|newcomer",
            "newcomer@example.com",
            true,
        ))
        .await
        .unwrap();

    let body = response_body(response).await;
    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["id"], "workspace_1");
    assert_ne!(body[0]["name"], "My workspace");
}

#[tokio::test]
async fn unverified_email_never_claims_a_pending_invitation() {
    let repository = repository_with_owned_workspace();
    let app = app_with_repository(repository.clone());
    invite(&app, "invitee@example.com").await;

    let body = response_body(
        app.clone()
            .oneshot(list_workspaces("auth0|spoof", "invitee@example.com", false))
            .await
            .unwrap(),
    )
    .await;
    assert!(body
        .as_array()
        .unwrap()
        .iter()
        .all(|w| w["id"] != "workspace_1"));
    assert!(repository
        .get_membership("workspace_1", "auth0|spoof")
        .await
        .unwrap()
        .is_none());

    // The invitation survives the unverified attempt, so the verified owner of the address still claims it.
    let body = response_body(
        app.oneshot(list_workspaces("auth0|real", "invitee@example.com", true))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(body[0]["id"], "workspace_1");
}

#[tokio::test]
async fn claimed_invitation_never_demotes_an_existing_owner() {
    let repository = repository_with_owned_workspace();
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: "auth0|coowner".into(),
        role: WorkspaceRole::Owner,
    });
    let app = app_with_repository(repository.clone());
    invite(&app, "coowner@example.com").await;

    let response = app
        .clone()
        .oneshot(list_workspaces(
            "auth0|coowner",
            "coowner@example.com",
            true,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        repository
            .get_membership("workspace_1", "auth0|coowner")
            .await
            .unwrap()
            .unwrap()
            .role,
        WorkspaceRole::Owner
    );

    // The invite was consumed: once the membership is gone, no invitation remains to restore it.
    repository
        .delete_membership("workspace_1", "auth0|coowner")
        .await
        .unwrap();
    let body = response_body(
        app.oneshot(list_workspaces(
            "auth0|coowner",
            "coowner@example.com",
            true,
        ))
        .await
        .unwrap(),
    )
    .await;
    assert_eq!(body[0]["name"], "My workspace");
}

#[tokio::test]
async fn invited_new_user_calling_default_first_gets_the_invited_workspace() {
    let app = app_with_repository(repository_with_owned_workspace());
    invite(&app, "newcomer@example.com").await;

    let request = Request::post("/v1/workspaces/default")
        .header("x-auth-service-key", SERVICE_KEY)
        .header(
            "authorization",
            bearer("auth0|newcomer", "newcomer@example.com", true),
        )
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body["workspace"]["id"], "workspace_1");
    assert_eq!(body["created"], false);
}

#[tokio::test]
async fn archived_workspace_invitation_is_not_claimed() {
    let repository = repository_with_owned_workspace();
    let app = app_with_repository(repository.clone());
    invite(&app, "invitee@example.com").await;
    repository.archive_workspace("workspace_1").await.unwrap();

    let body = response_body(
        app.oneshot(list_workspaces("auth0|new", "invitee@example.com", true))
            .await
            .unwrap(),
    )
    .await;

    assert!(body
        .as_array()
        .unwrap()
        .iter()
        .all(|w| w["id"] != "workspace_1"));
    assert!(repository
        .get_membership("workspace_1", "auth0|new")
        .await
        .unwrap()
        .is_none());
}
