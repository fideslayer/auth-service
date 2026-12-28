use std::sync::Arc;

use axum::http::{
    header::{AUTHORIZATION, CONTENT_TYPE},
    HeaderValue, Method,
};
use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};
use reqwest::Client;
use tower_http::cors::{AllowOrigin, CorsLayer};

use super::{
    account, authorize, github_actions, health, openapi, registry_token, state::AppState,
    user_capabilities, verify_controller, workspace_grants, workspace_roles, workspaces,
};
use crate::{
    config::Settings, error::ServiceError, user_capabilities::DynUserCapabilityRepository,
    workspaces::DynWorkspaceRepository,
};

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
            "/v1/workspaces/{workspace_id}/grants",
            get(workspace_grants::list_grants).post(workspace_grants::create_grant),
        )
        .route(
            "/v1/workspaces/{workspace_id}/grants/{grant_id}",
            delete(workspace_grants::delete_grant),
        )
        .route(
            "/v1/workspaces/{workspace_id}/members/{user_id}/reset-access",
            post(workspace_grants::reset_member_access),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agents/{agent_id}",
            put(workspace_grants::put_agent).delete(workspace_grants::delete_agent),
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
            "/v1/service/workspaces/existence",
            post(workspaces::workspace_existence),
        )
        .route(
            "/v1/workspace-roles",
            post(workspace_roles::list_workspace_roles),
        )
        .route("/v1/account", delete(account::delete_account))
        .merge(openapi::ApiDoc::swagger())
        // Unknown paths and methods answer with the JSON error body too.
        .fallback(|| async { ServiceError::NotFound })
        .method_not_allowed_fallback(|| async { ServiceError::MethodNotAllowed })
        .layer(web_cors())
        .with_state(AppState {
            settings,
            client,
            cache: crate::auth::JwksCache::default(),
            github_cache: crate::auth::JwksCache::default(),
            workspace_repository,
            user_capability_repository,
        })
}

/// Origins from `WEB_CORS_ALLOWED_ORIGINS` (comma-separated, exact `https://` origins). Unset allows none.
fn web_cors() -> CorsLayer {
    let origins: Vec<HeaderValue> = std::env::var("WEB_CORS_ALLOWED_ORIGINS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE])
}
