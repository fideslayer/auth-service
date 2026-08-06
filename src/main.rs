//! Standalone FidesLayer identity verification service.

mod api;
mod auth;
mod authorization;
mod config;
mod error;

use std::{net::SocketAddr, sync::Arc};

use config::Settings;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let settings = Arc::new(Settings::from_env()?);
    let bind_addr: SocketAddr = settings.bind_addr.parse()?;
    let client = reqwest::Client::builder()
        .timeout(settings.jwks_request_timeout)
        .build()?;
    api::serve(api::router(settings, client), bind_addr).await
}
