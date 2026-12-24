// The env lock must span each whole test: the registry settings live in the process env.
#![allow(clippy::await_holding_lock)]

use std::sync::Arc;

use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use super::{
    registry_token::support::no_registry_env,
    router,
    support_tests::{settings, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::{
    config::{IdpUserDeletion, Settings},
    user_capabilities::{
        CustomAgentCapability, InMemoryUserCapabilityRepository, UserCapabilityProfile,
        UserCapabilityRepository,
    },
    workspaces::{
        InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRepository,
        WorkspaceRole,
    },
};

const USER: &str = "auth0|integration";

fn delete_request() -> Request<axum::body::Body> {
    Request::delete("/v1/account")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .body(axum::body::Body::empty())
        .unwrap()
}

async fn seeded() -> (
    Arc<InMemoryWorkspaceRepository>,
    Arc<InMemoryUserCapabilityRepository>,
) {
    let workspaces = Arc::new(InMemoryWorkspaceRepository::new());
    let now = jiff::Timestamp::now();
    workspaces.seed_workspace(Workspace {
        id: "workspace_1".into(),
        name: "One".into(),
        created_by: USER.into(),
        registry_url: None,
        archived_at: None,
        created_at: now,
        updated_at: now,
    });
    let membership = WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: USER.into(),
        role: WorkspaceRole::Owner,
    };
    workspaces.upsert_membership(membership).await.unwrap();
    let capabilities = Arc::new(InMemoryUserCapabilityRepository::default());
    let profile = UserCapabilityProfile {
        requested_capabilities: vec![CustomAgentCapability::Read],
        updated_at: None,
    };
    capabilities.replace_profile(USER, profile).await.unwrap();
    (workspaces, capabilities)
}

fn app(
    settings: Settings,
) -> (
    axum::Router,
    Arc<InMemoryWorkspaceRepository>,
    Arc<InMemoryUserCapabilityRepository>,
) {
    let (workspaces, capabilities) = futures_block(seeded());
    let router = router(
        Arc::new(settings),
        reqwest::Client::new(),
        workspaces.clone(),
        capabilities.clone(),
    );
    (router, workspaces, capabilities)
}

fn futures_block<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::task::block_in_place(|| tokio::runtime::Handle::current().block_on(future))
}

#[tokio::test(flavor = "multi_thread")]
async fn with_idp_user_deletion_none_the_account_is_deleted_locally() {
    let _env = no_registry_env();
    let settings = Settings {
        idp_user_deletion: IdpUserDeletion::None,
        ..settings()
    };
    let (app, workspaces, capabilities) = app(settings);

    let response = app.oneshot(delete_request()).await.unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(workspaces
        .get_membership("workspace_1", USER)
        .await
        .unwrap()
        .is_none());
    let profile = capabilities.get_profile(USER).await.unwrap();
    assert!(profile.requested_capabilities.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_half_configured_management_client_is_still_an_error() {
    let _env = no_registry_env();
    let settings = Settings {
        management_client_secret: None,
        ..settings()
    };
    let (app, workspaces, _) = app(settings);

    let response = app.oneshot(delete_request()).await.unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    // Local rows go first, so the failed IdP call loses nothing and a retry still reaches the IdP.
    assert!(workspaces
        .get_membership("workspace_1", USER)
        .await
        .unwrap()
        .is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_endpoint_deletes_a_sole_owned_workspace_in_none_mode() {
    let _env = no_registry_env();
    let settings = Settings {
        idp_user_deletion: IdpUserDeletion::None,
        ..settings()
    };
    let (app, workspaces, _) = app(settings);

    let response = app.oneshot(delete_request()).await.unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(workspaces
        .get_workspace("workspace_1")
        .await
        .unwrap()
        .is_none());
}
