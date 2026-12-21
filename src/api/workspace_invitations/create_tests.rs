use axum::http::StatusCode;
use serde_json::json;
use tower::ServiceExt;

use super::support_tests::{post_membership, repository_with_owned_workspace, OWNER};
use crate::api::support_tests::{app_with_repository, response_body};
use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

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
    let mut body = response_body(response).await;
    let expires_at: jiff::Timestamp = body["expires_at"].as_str().unwrap().parse().unwrap();
    let until_expiry = expires_at.duration_since(jiff::Timestamp::now());
    assert!(
        until_expiry > jiff::SignedDuration::from_hours(167)
            && until_expiry <= jiff::SignedDuration::from_hours(168),
        "the invitation must expire in 7 days, got {until_expiry:?}"
    );
    body.as_object_mut().unwrap().remove("expires_at");
    assert_eq!(
        body,
        json!({
            "workspace_id": "workspace_1",
            "email": "invitee@example.com",
            "role": "member",
            "status": "pending",
            "email_delivery": "skipped"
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
