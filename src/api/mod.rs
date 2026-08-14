mod account;
mod authorize;
mod health;
pub(crate) mod openapi;
mod relationships;
mod server;
mod state;
mod user_capabilities;
#[path = "verify.controller.rs"]
mod verify_controller;
#[path = "verify.service.rs"]
mod verify_service;
mod workspaces;

use std::sync::Arc;

use axum::{routing::delete, routing::get, routing::patch, routing::post, Router};
use reqwest::Client;

use crate::{
    config::Settings, user_capabilities::DynUserCapabilityRepository,
    workspaces::DynWorkspaceRepository,
};

pub(crate) use server::serve;
use state::AppState;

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
            "/v1/workspaces/{workspace_id}/invitations",
            get(workspaces::invitations::list).post(workspaces::invitations::create),
        )
        .route(
            "/v1/workspaces/{workspace_id}/invitations/{invitation_id}",
            delete(workspaces::invitations::revoke),
        )
        .route(
            "/v1/workspace-invitations/{invitation_id}/accept",
            post(workspaces::invitations::accept),
        )
        .route(
            "/v1/resources/owner",
            post(relationships::create_owner_relationship),
        )
        .route("/v1/account", delete(account::delete_account))
        .merge(openapi::ApiDoc::swagger())
        .with_state(AppState {
            settings,
            client,
            cache: crate::auth::JwksCache::default(),
            workspace_repository,
            user_capability_repository,
        })
}

#[cfg(test)]
#[path = "authorize_tests.rs"]
mod authorize_tests;

#[cfg(test)]
#[path = "health_tests.rs"]
mod health_tests;

#[cfg(test)]
#[path = "openapi_tests.rs"]
mod openapi_tests;

#[cfg(test)]
#[path = "relationships_tests.rs"]
mod relationships_tests;

#[cfg(test)]
#[path = "support_tests.rs"]
mod support_tests;

#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tokens_tests;

#[cfg(test)]
#[path = "verify_fga_tests.rs"]
mod verify_fga_tests;

#[cfg(test)]
#[path = "verify_tests.rs"]
mod verify_tests;

#[cfg(test)]
#[path = "workspaces_fga_tests.rs"]
mod workspaces_fga_tests;

#[cfg(test)]
#[path = "list_tests.rs"]
mod list_tests;

#[cfg(test)]
#[path = "user_capabilities_tests.rs"]
mod user_capabilities_tests;

#[cfg(test)]
#[path = "workspaces_tests.rs"]
mod workspaces_tests;
