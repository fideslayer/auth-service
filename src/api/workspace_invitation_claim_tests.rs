use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{
    support_tests::{app_with_repository, response_body, SERVICE_KEY},
    workspace_invitations_support_tests::{
        bearer, invite, list_workspaces, repository_with_owned_workspace,
    },
};
use crate::workspaces::{WorkspaceRepository, WorkspaceRole};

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
