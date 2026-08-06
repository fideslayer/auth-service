mod account;
mod authorize;
mod health;
mod openapi;
mod server;
mod state;
mod verify;

use std::sync::Arc;

use axum::{routing::delete, routing::get, routing::post, Router};
use reqwest::Client;

use crate::config::Settings;

pub(crate) use server::serve;
use state::AppState;

pub(crate) fn router(settings: Arc<Settings>, client: Client) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/v1/verify", post(verify::verify))
        .route("/v1/authorize", post(authorize::authorize))
        .route("/v1/account", delete(account::delete_account))
        .merge(openapi::ApiDoc::swagger())
        .with_state(AppState {
            settings,
            client,
            cache: crate::auth::JwksCache::default(),
        })
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
