//! The capability list of an agent and of a key follows their rows, and `/v1/verify`
//! gives them no workspace of their own.

use super::{
    support_tests::{app_with_repository, response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
    workspace_access_api_tests::seed_workspace,
};
use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess, PermissionsMode},
    grants::{Grant, GrantAction, SystemScope, ALL_ENVIRONMENTS, ALL_RESOURCES},
};
use crate::workspaces::{
    GrantRepository, InMemoryWorkspaceRepository, WorkspaceMembership, WorkspaceRole,
};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

fn rows(actions: &[GrantAction]) -> Vec<Grant> {
    actions
        .iter()
        .flat_map(|&action| {
            ALL_RESOURCES.iter().map(move |&resource| Grant {
                action,
                resource,
                systems: SystemScope::All,
                environments: ALL_ENVIRONMENTS.to_vec(),
            })
        })
        .collect()
}

/// `maya` is a custom member who may view, create and edit everything.
pub(super) fn repository() -> Arc<InMemoryWorkspaceRepository> {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "shared");
    for (user, role) in [
        ("auth0|owner", WorkspaceRole::Owner),
        ("auth0|maya", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "shared".into(),
            user_id: user.into(),
            role,
        });
    }
    repository.seed_member_access(
        "shared",
        "auth0|maya",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: rows(&[GrantAction::View, GrantAction::Create, GrantAction::Edit]),
        },
    );
    repository
}

/// What `POST /v1/verify` returns for a subject: its workspaces, then its capabilities.
async fn verify(
    repository: &Arc<InMemoryWorkspaceRepository>,
    subject: &str,
) -> (Vec<String>, Vec<String>) {
    let mut claims = valid_claims();
    claims["sub"] = json!(subject);
    let response = app_with_repository(repository.clone())
        .oneshot(
            Request::post("/v1/verify")
                .header("x-auth-service-key", SERVICE_KEY)
                .header("authorization", format!("Bearer {}", token(claims)))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    (
        serde_json::from_value::<Vec<String>>(body["workspace_ids"].clone()).unwrap(),
        serde_json::from_value::<Vec<String>>(body["effective_capabilities"].clone()).unwrap(),
    )
}

#[tokio::test]
async fn an_agent_is_counted_by_its_rows_and_gets_no_workspace_of_its_own() {
    let repository = repository();
    repository.seed_agent_access(
        "shared",
        "agent|maya",
        AgentAccess {
            person_user_id: "auth0|maya".into(),
            mode: PermissionsMode::Custom,
        },
    );
    let (workspaces, capabilities) = verify(&repository, "agent|maya").await;
    assert_eq!(
        (workspaces, capabilities),
        (vec!["shared".to_string()], vec![])
    );
    repository.seed_agent_grants("shared", "agent|maya", rows(&[GrantAction::View]));
    let (_, capabilities) = verify(&repository, "agent|maya").await;
    assert_eq!(capabilities, ["read"]);
}

#[tokio::test]
async fn a_default_agent_follows_its_person_and_a_key_follows_its_rows() {
    let repository = repository();
    repository.seed_agent_access(
        "shared",
        "agent|maya",
        AgentAccess {
            person_user_id: "auth0|maya".into(),
            mode: PermissionsMode::DefaultFull,
        },
    );
    let (_, capabilities) = verify(&repository, "agent|maya").await;
    assert_eq!(capabilities, ["read", "write"]);
    repository.seed_key_grants("shared", "key|ci", rows(&[GrantAction::View]));
    let (workspaces, capabilities) = verify(&repository, "key|ci").await;
    assert_eq!(
        (workspaces, capabilities),
        (vec!["shared".to_string()], vec!["read".to_string()])
    );
}

#[tokio::test]
async fn a_subject_with_no_row_still_gets_a_workspace_of_its_own_as_before() {
    let repository = repository();
    let (workspaces, _) = verify(&repository, "auth0|newcomer").await;
    assert_eq!(workspaces.len(), 1);
    assert_ne!(workspaces[0], "shared");
    assert!(repository
        .list_principal_workspaces("auth0|newcomer")
        .await
        .unwrap()
        .is_empty());
}
