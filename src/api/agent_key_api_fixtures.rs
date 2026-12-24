//! Fixtures for the agent and key access API tests: a custom member `maya`, her agent, and keys.
use super::{
    support_tests::{response_body, valid_claims, SERVICE_KEY},
    tokens_tests::token,
    workspace_access_api_tests::seed_workspace,
};
use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess, PermissionsMode},
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
};
use crate::workspaces::{InMemoryWorkspaceRepository, WorkspaceMembership, WorkspaceRole};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

pub(super) fn rows(resource: GrantResource, actions: &[GrantAction]) -> Vec<Grant> {
    actions
        .iter()
        .map(|&action| Grant {
            action,
            resource,
            systems: SystemScope::All,
            environments: ALL_ENVIRONMENTS.to_vec(),
        })
        .collect()
}

/// `maya` is a custom member who may view and create runs. `agent` is hers.
pub(super) fn seeded() -> Arc<InMemoryWorkspaceRepository> {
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
            grants: rows(
                GrantResource::Runs,
                &[GrantAction::View, GrantAction::Create],
            ),
        },
    );
    repository
}

pub(super) fn seed_agent(
    repository: &InMemoryWorkspaceRepository,
    mode: PermissionsMode,
    grants: Vec<Grant>,
) {
    repository.seed_agent_access(
        "shared",
        "agent|maya",
        AgentAccess {
            person_user_id: "auth0|maya".into(),
            mode,
        },
    );
    repository.seed_agent_grants("shared", "agent|maya", grants);
}

pub(super) async fn authorize(app: &axum::Router, subject: &str, action: &str) -> bool {
    let mut claims = valid_claims();
    claims["sub"] = json!(subject);
    let response = app
        .clone()
        .oneshot(
            Request::post("/v1/authorize")
                .header("content-type", "application/json")
                .header("x-auth-service-key", SERVICE_KEY)
                .header("authorization", format!("Bearer {}", token(claims)))
                .body(Body::from(
                    json!({"action": action, "resource": {
                        "resource_type": "run", "resource_id": "run_1",
                        "workspace_id": "shared", "environment": "staging",
                        "system_id": "system_a"}})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    response_body(response).await["allow"].as_bool().unwrap()
}

pub(super) async fn check(app: &axum::Router, subject: &str, action: &str) -> bool {
    let response = app
        .clone()
        .oneshot(
            Request::post("/v1/service/workspace-actions/check")
                .header("content-type", "application/json")
                .header("x-auth-service-key", SERVICE_KEY)
                .body(Body::from(
                    json!({"subject_id": subject, "workspace_id": "shared", "action": action})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    response_body(response).await["allow"].as_bool().unwrap()
}
