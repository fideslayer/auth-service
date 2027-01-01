//! Shared Auth Service runtime and generated API contract support.

mod api;
mod auth;
mod authorization;
mod clock;
mod config;
mod error;
mod error_body;
#[cfg(test)]
mod error_tests;
#[cfg(test)]
mod error_trace_tests;
mod invitation_email;
#[cfg(test)]
mod log_capture;
mod outbound_trace;
mod registry_cleanup;

mod telemetry;
#[cfg(test)]
mod telemetry_tests;
#[cfg(test)]
mod telemetry_uri_tests;
mod timestamps;
mod trace_ids;
mod user_capabilities;
#[allow(dead_code)]
mod workspaces;

use std::{net::SocketAddr, sync::Arc};

use config::Settings;
use telemetry::init as init_telemetry;
use tower_http::trace::TraceLayer;
use workspaces::PostgresWorkspaceRepository;

/// Serializes the `OpenAPI` contract generated from Auth Service route annotations.
///
/// # Errors
///
/// Returns an error if the generated contract cannot be serialized as JSON.
pub fn generated_openapi_json() -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&api::openapi::ApiDoc::document())
}

/// Starts the Auth Service HTTP server using its environment-backed settings.
///
/// # Errors
///
/// Returns an error if telemetry, configuration, network client construction,
/// persistence initialization, or HTTP server startup fails.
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
    .layer(
        TraceLayer::new_for_http()
            .make_span_with(telemetry::request_span)
            .on_response(telemetry::record_response),
    );
    api::serve(app, bind_addr).await
}
