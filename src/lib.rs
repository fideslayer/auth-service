//! Shared Auth Service runtime and generated API contract support.

mod api;
mod auth;
mod authorization;
mod config;
mod error;
#[cfg(test)]
mod error_tests;

mod telemetry;
mod user_capabilities;
#[allow(dead_code)]
mod workspaces;

use std::{net::SocketAddr, sync::Arc};

use config::Settings;
use telemetry::init as init_telemetry;
use tower_http::trace::TraceLayer;
use workspaces::PostgresWorkspaceRepository;

/// Serializes the OpenAPI contract generated from Auth Service route annotations.
pub fn generated_openapi_json() -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&api::openapi::ApiDoc::document())
}

/// Starts the Auth Service HTTP server using its environment-backed settings.
pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let _telemetry = init_telemetry("fideslayer-auth-service")?;
    let settings = Arc::new(Settings::from_env()?);
    let bind_addr: SocketAddr = settings.bind_addr.parse()?;
    let client = reqwest::Client::builder()
        .timeout(settings.jwks_request_timeout)
        .build()?;
    let workspace_repository = Arc::new(PostgresWorkspaceRepository::connect(&settings).await?);
    let user_capability_repository = Arc::new(
        user_capabilities::PostgresUserCapabilityRepository::new(workspace_repository.pool.clone()),
    );
    let app = api::router(
        settings,
        client,
        workspace_repository,
        user_capability_repository,
    )
    .layer(TraceLayer::new_for_http().make_span_with(telemetry::request_span));
    api::serve(app, bind_addr).await
}
