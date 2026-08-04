//! Standalone FidesLayer identity verification service.

mod auth;
mod error;
mod settings;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use settings::Settings;

#[derive(Clone)]
struct AppState {
    settings: Arc<Settings>,
    client: reqwest::Client,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    ok: bool,
    service: &'static str,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Arc::new(Settings::from_env()?);
    let bind_addr: SocketAddr = settings.bind_addr.parse()?;
    let state = AppState {
        settings,
        client: reqwest::Client::new(),
    };
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/verify", post(verify))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    println!("auth service listening on http://{bind_addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "fideslayer-auth-service",
    })
}

async fn verify(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<auth::AuthenticatedPrincipal>, error::ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    Ok(Json(
        auth::verify_bearer(&headers, &state.client, &state.settings).await?,
    ))
}
