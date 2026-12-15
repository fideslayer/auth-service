use axum::http::StatusCode;
use tower::ServiceExt;

use super::support_tests::{
    default_workspace_request, invite, list_workspaces, repository_with_owned_workspace,
};
use crate::api::support_tests::{app_with_repository, response_body};
use crate::workspaces::{WorkspaceMembership, WorkspaceRepository, WorkspaceRole};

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
async fn existing_user_with_a_default_keeps_it_after_an_invite() {
    let app = app_with_repository(repository_with_owned_workspace());
    let first = response_body(
        app.clone()
            .oneshot(default_workspace_request(
                "auth0|member",
                "member@example.com",
            ))
            .await
            .unwrap(),
    )
    .await;
    invite(&app, "member@example.com").await;

    let body = response_body(
        app.oneshot(default_workspace_request(
            "auth0|member",
            "member@example.com",
        ))
        .await
        .unwrap(),
    )
    .await;
    assert_eq!(body["workspace"]["id"], first["workspace"]["id"]);
    assert_eq!(body["created"], false);
}

#[tokio::test]
async fn invited_new_user_second_default_call_does_not_create_my_workspace() {
    let app = app_with_repository(repository_with_owned_workspace());
    invite(&app, "newcomer@example.com").await;
    let first = response_body(
        app.clone()
            .oneshot(default_workspace_request(
                "auth0|newcomer",
                "newcomer@example.com",
            ))
            .await
            .unwrap(),
    )
    .await;

    let second = response_body(
        app.oneshot(default_workspace_request(
            "auth0|newcomer",
            "newcomer@example.com",
        ))
        .await
        .unwrap(),
    )
    .await;
    assert_eq!(second["workspace"]["id"], first["workspace"]["id"]);
    assert_eq!(second["workspace"]["id"], "workspace_1");
    assert_eq!(second["created"], false);
}
