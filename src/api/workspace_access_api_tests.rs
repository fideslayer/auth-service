use super::support_tests::{app_with_repository, response_body, SERVICE_KEY};
use crate::authorization::grant_rules::{MemberAccess, PermissionsMode};
use crate::workspaces::{
    InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole,
};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

pub(super) fn seed_workspace(repository: &InMemoryWorkspaceRepository, id: &str) {
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: id.into(),
        name: id.into(),
        created_by: "auth0|owner".into(),
        archived_at: None,
        created_at: now,
        updated_at: now,
        registry_url: None,
    });
}

async fn check(app: &axum::Router, subject: &str, workspace: &str, action: &str) -> bool {
    let response = app
        .clone()
        .oneshot(
            Request::post("/v1/service/workspace-actions/check")
                .header("content-type", "application/json")
                .header("x-auth-service-key", SERVICE_KEY)
                .body(Body::from(
                    json!({"subject_id": subject, "workspace_id": workspace, "action": action})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    response_body(response).await["allow"].as_bool().unwrap()
}

#[tokio::test]
async fn custom_member_with_no_rows_is_denied_through_the_api() {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "shared");
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "shared".to_string(),
        user_id: "auth0|owner".into(),
        role: WorkspaceRole::Owner,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "shared".to_string(),
        user_id: "auth0|custom".into(),
        role: WorkspaceRole::Member,
    });
    repository.seed_member_access(
        "shared",
        "auth0|custom",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: Vec::new(),
        },
    );
    let app = app_with_repository(repository);

    assert!(!check(&app, "auth0|custom", "shared", "read").await);
}

#[tokio::test]
async fn sole_member_with_no_rows_is_allowed_through_the_api() {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "solo");
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "solo".to_string(),
        user_id: "auth0|solo".into(),
        role: WorkspaceRole::Owner,
    });
    repository.seed_member_access(
        "solo",
        "auth0|solo",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: Vec::new(),
        },
    );
    let app = app_with_repository(repository);

    assert!(check(&app, "auth0|solo", "solo", "read").await);
}

#[tokio::test]
async fn narrow_system_rows_deny_workspace_wide_delete_through_the_service_check() {
    use crate::authorization::grants::{
        Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS,
    };
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "shared");
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "shared".into(),
        user_id: "auth0|owner".into(),
        role: WorkspaceRole::Owner,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "shared".into(),
        user_id: "auth0|narrow".into(),
        role: WorkspaceRole::Member,
    });
    let grants = [
        GrantResource::Runs,
        GrantResource::Flows,
        GrantResource::Systems,
        GrantResource::Reports,
        GrantResource::Access,
    ]
    .into_iter()
    .map(|resource| Grant {
        action: GrantAction::Delete,
        resource,
        systems: SystemScope::Only(vec!["system_a".into()]),
        environments: ALL_ENVIRONMENTS.to_vec(),
    })
    .collect();
    repository.seed_member_access(
        "shared",
        "auth0|narrow",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants,
        },
    );
    let app = app_with_repository(repository);

    assert!(!check(&app, "auth0|narrow", "shared", "delete").await);
}
