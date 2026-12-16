mod account;
mod authorize;
mod github_actions;
mod health;
#[cfg(test)]
mod mcp_capability_tests;
#[cfg(test)]
mod mcp_narrow_capability_tests;
pub(crate) mod openapi;
mod registry_token;
mod server;
mod state;
mod user_capabilities;
mod verify_capabilities;
#[path = "verify.controller.rs"]
mod verify_controller;
#[path = "verify.service.rs"]
mod verify_service;
#[cfg(test)]
mod workspace_access_api_tests;
#[cfg(test)]
mod workspace_invitations;
#[cfg(test)]
#[path = "workspace_registry_url/rejects.rs"]
mod workspace_registry_url_rejects;
#[cfg(test)]
#[path = "workspace_registry_url/tests.rs"]
mod workspace_registry_url_tests;
mod workspace_roles;
#[cfg(test)]
mod workspace_service_action_tests;
mod workspaces;
use crate::{
    config::Settings, user_capabilities::DynUserCapabilityRepository,
    workspaces::DynWorkspaceRepository,
};
use axum::{routing::delete, routing::get, routing::patch, routing::post, routing::put, Router};
use reqwest::Client;
pub(crate) use server::serve;
use state::AppState;
use std::sync::Arc;
pub(crate) fn router(
    settings: Arc<Settings>,
    client: Client,
    workspace_repository: DynWorkspaceRepository,
    user_capability_repository: DynUserCapabilityRepository,
) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/v1/verify", post(verify_controller::verify))
        .route(
            "/v1/me/custom-agent/capabilities",
            get(user_capabilities::get_profile).put(user_capabilities::replace_profile),
        )
        .route(
            "/v1/github-actions/verify",
            post(github_actions::verify_github_actions),
        )
        .route("/v1/authorize", post(authorize::authorize))
        .route(
            "/v1/workspaces",
            get(workspaces::list_workspaces).post(workspaces::create_workspace),
        )
        .route(
            "/v1/workspaces/{workspace_id}",
            get(workspaces::get_workspace).patch(workspaces::update_workspace),
        )
        .route(
            "/v1/workspaces/default",
            post(workspaces::provision_default_workspace),
        )
        .route(
            "/v1/workspaces/{workspace_id}/registry-token",
            post(registry_token::issue_registry_token),
        )
        .route(
            "/v1/registry-token/jwks.json",
            get(registry_token::registry_token_jwks),
        )
        .route(
            "/v1/workspaces/{workspace_id}/registry-url",
            put(workspaces::set_registry_url),
        )
        .route(
            "/v1/workspaces/{workspace_id}/archive",
            post(workspaces::archive_workspace),
        )
        .route(
            "/v1/workspaces/{workspace_id}/memberships",
            get(workspaces::list_memberships).post(workspaces::create_membership),
        )
        .route(
            "/v1/workspaces/{workspace_id}/memberships/{user_id}",
            patch(workspaces::update_membership).delete(workspaces::delete_membership),
        )
        .route(
            "/v1/service/workspace-actions/check",
            post(workspaces::check_workspace_action),
        )
        .route(
            "/v1/workspace-roles",
            post(workspace_roles::list_workspace_roles),
        )
        .route("/v1/account", delete(account::delete_account))
        .merge(openapi::ApiDoc::swagger())
        .with_state(AppState {
            settings,
            client,
            cache: crate::auth::JwksCache::default(),
            github_cache: crate::auth::JwksCache::default(),
            workspace_repository,
            user_capability_repository,
        })
}

#[cfg(test)]
#[path = "account_status_tests.rs"]
mod account_status_tests;
#[cfg(test)]
#[path = "authorize_credential_type_tests.rs"]
mod authorize_credential_type_tests;
#[cfg(test)]
#[path = "authorize_tests.rs"]
mod authorize_tests;
#[cfg(test)]
#[path = "github_actions_tests.rs"]
mod github_actions_tests;
#[cfg(test)]
#[path = "health_tests.rs"]
mod health_tests;
#[cfg(test)]
#[path = "openapi_tests.rs"]
mod openapi_tests;
#[cfg(test)]
#[path = "support_tests.rs"]
mod support_tests;
#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tokens_tests;
#[cfg(test)]
#[path = "user_capabilities_tests.rs"]
mod user_capabilities_tests;
#[cfg(test)]
#[path = "verify_credential_type_tests.rs"]
mod verify_credential_type_tests;
#[cfg(test)]
#[path = "verify_tests.rs"]
mod verify_tests;
#[cfg(test)]
#[path = "verify_workspace_roles_tests.rs"]
mod verify_workspace_roles_tests;
#[cfg(test)]
#[path = "workspace_roles_removed_admin_tests.rs"]
mod workspace_roles_removed_admin_tests;
#[cfg(test)]
#[path = "workspace_roles_tests.rs"]
mod workspace_roles_tests;
