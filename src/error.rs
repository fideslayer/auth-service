use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;
use tracing::error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("configuration error: {0}")]
    Configuration(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let unauthorized = matches!(&self, Self::Unauthorized);
        if !unauthorized {
            error!(error = %self, "auth service request failed");
        }
        let (status, message) = if unauthorized {
            (StatusCode::UNAUTHORIZED, "unauthorized")
        } else {
            (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
        };
        (
            status,
            Json(ErrorResponse {
                error: message.to_string(),
            }),
        )
            .into_response()
    }
}
