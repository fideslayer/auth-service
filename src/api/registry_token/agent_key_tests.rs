use std::sync::Arc;

use axum::http::StatusCode;

use super::support::{block_on, post_token, set_env, signing_key_pem, ENV_LOCK};
use crate::{
    api::support_tests::settings,
    authorization::{
        grant_rules::{AgentAccess, PermissionsMode},
        grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    },
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole},
};

/// Workspace `one` with the member `auth0|member`.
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
        user_id: "auth0|member".into(),
        role: WorkspaceRole::Member,
    });
    repository
}

fn app_with_repository(repository: Arc<InMemoryWorkspaceRepository>) -> axum::Router {
    crate::api::router(
        Arc::new(settings()),
        reqwest::Client::new(),
        repository,
        Arc::new(InMemoryUserCapabilityRepository::default()),
    )
}

fn view_rows() -> Vec<Grant> {
    vec![Grant {
        action: GrantAction::View,
        resource: GrantResource::Flows,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }]
}

fn agent_of_member(mode: PermissionsMode) -> AgentAccess {
    AgentAccess {
        person_user_id: "auth0|member".into(),
        mode,
    }
}

#[test]
fn default_agent_of_a_member_gets_a_token() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let repository = seeded_repository();
        repository.seed_agent_access(
            "one",
            "agent|member",
            agent_of_member(PermissionsMode::DefaultFull),
        );
        let app = app_with_repository(repository);
        let response = post_token(&app, "agent|member").await;
        assert_eq!(response.status(), StatusCode::OK);
    });
}

#[test]
fn custom_agent_needs_a_view_row_for_a_token() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let repository = seeded_repository();
        repository.seed_agent_access(
            "one",
            "agent|empty",
            agent_of_member(PermissionsMode::Custom),
        );
        repository.seed_agent_access(
            "one",
            "agent|viewer",
            agent_of_member(PermissionsMode::Custom),
        );
        repository.seed_agent_grants("one", "agent|viewer", view_rows());
        let app = app_with_repository(repository);
        assert_eq!(
            post_token(&app, "agent|empty").await.status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            post_token(&app, "agent|viewer").await.status(),
            StatusCode::OK
        );
    });
}

#[test]
fn key_needs_a_view_row_for_a_token() {
    let _guard = ENV_LOCK.lock().unwrap();
    set_env(Some(&signing_key_pem()));
    block_on(async {
        let repository = seeded_repository();
        repository.seed_key_grants("one", "key|ci", view_rows());
        repository.seed_key_grants(
            "one",
            "key|writer",
            vec![Grant {
                action: GrantAction::Create,
                ..view_rows().remove(0)
            }],
        );
        let app = app_with_repository(repository);
        assert_eq!(post_token(&app, "key|ci").await.status(), StatusCode::OK);
        assert_eq!(
            post_token(&app, "key|writer").await.status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            post_token(&app, "key|unknown").await.status(),
            StatusCode::FORBIDDEN
        );
    });
}
