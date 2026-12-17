use super::support_tests::{app_with_seeded_memberships, response_body, SERVICE_KEY};
use crate::workspaces::WorkspaceRole;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn service_action_checks_persisted_subject_workspace_and_owner_role() {
    let app = app_with_seeded_memberships(
        &["one", "two"],
        &[
            ("one", "auth0|owner", WorkspaceRole::Owner),
            ("one", "auth0|member", WorkspaceRole::Member),
        ],
    );
    for (subject, workspace, action, allowed) in [
        ("auth0|owner", "one", "delete", true),
        ("auth0|member", "one", "read", true),
        ("auth0|member", "one", "write", true),
        ("auth0|member", "one", "delete", true),
        ("auth0|member", "one", "manage_access", true),
        ("auth0|owner", "two", "read", false),
        ("auth0|stranger", "one", "write", false),
        ("auth0|owner", "missing", "read", false),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::post("/v1/service/workspace-actions/check")
                    .header("content-type", "application/json")
                    .header("x-auth-service-key", SERVICE_KEY)
                    .body(Body::from(
                        json!({"subject_id":subject,"workspace_id":workspace,"action":action})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response_body(response).await["allow"],
            allowed,
            "{subject}/{workspace}/{action}"
        );
    }
}

#[tokio::test]
async fn service_action_denies_archived_workspace_even_for_owner() {
    use crate::workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceMembership};
    let repository = std::sync::Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    repository.seed_workspace(Workspace {
        id: "archived".into(),
        name: "Archived".into(),
        created_by: "auth0|owner".into(),
        archived_at: Some(now),
        created_at: now,
        updated_at: now,
        registry_url: None,
    });
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "archived".into(),
        user_id: "auth0|owner".into(),
        role: WorkspaceRole::Owner,
    });
    let app = super::support_tests::app_with_repository(repository);
    for action in ["read", "write", "delete", "manage_access"] {
        let response = app.clone().oneshot(
            Request::post("/v1/service/workspace-actions/check")
                .header("content-type", "application/json")
                .header("x-auth-service-key", SERVICE_KEY)
                .body(Body::from(json!({"subject_id":"auth0|owner", "workspace_id":"archived", "action":action}).to_string()))
                .unwrap()
        ).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response_body(response).await["allow"], false, "{action}");
    }
}

#[tokio::test]
async fn service_action_rejects_missing_or_wrong_service_key() {
    for key in [None, Some("wrong")] {
        let mut request = Request::post("/v1/service/workspace-actions/check")
            .header("content-type", "application/json");
        if let Some(key) = key {
            request = request.header("x-auth-service-key", key);
        }
        let response = super::support_tests::app().oneshot(request.body(Body::from(
            json!({"subject_id":"auth0|integration","workspace_id":"workspace_1","action":"write"}).to_string()
        )).unwrap()).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
