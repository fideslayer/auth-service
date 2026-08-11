//! Standalone FidesLayer identity verification service.

mod api;
mod auth;
mod authorization;
mod config;
mod error;
mod openfga_runtime_config;
mod telemetry;
#[allow(dead_code)]
mod workspaces;

use std::{net::SocketAddr, sync::Arc};

use config::Settings;
use telemetry::init as init_telemetry;
use tower_http::trace::TraceLayer;
use workspaces::PostgresWorkspaceRepository;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _telemetry = init_telemetry("fideslayer-auth-service")?;
    let settings = Arc::new(Settings::from_env()?);
    let bind_addr: SocketAddr = settings.bind_addr.parse()?;
    let client = reqwest::Client::builder()
        .timeout(settings.jwks_request_timeout)
        .build()?;
    let workspace_repository = Arc::new(PostgresWorkspaceRepository::connect(&settings).await?);
    let app = api::router(settings, client, workspace_repository)
        .layer(TraceLayer::new_for_http().make_span_with(telemetry::request_span));
    api::serve(app, bind_addr).await
}
