use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;
use tracing::error;
use utoipa::ToSchema;

mod framework;
#[cfg(test)]
mod framework_tests;

pub(crate) use framework::framework_error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("configuration error: {0}")]
    Configuration(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("not found")]
    NotFound,
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("conflict: {0}")]
    Conflict(String),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Migration(#[from] sqlx::migrate::MigrateError),
}

/// Stable, machine-readable kind of an error answer.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ErrorCode {
    Unauthorized,
    Forbidden,
    NotFound,
    BadRequest,
    Conflict,
    MethodNotAllowed,
    InvalidRequest,
    Internal,
}

impl ErrorCode {
    /// The one place that pairs a code with its status.
    const fn status(self) -> StatusCode {
        match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Conflict => StatusCode::CONFLICT,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::InvalidRequest => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The code of `status`. A status with no code of its own is `Internal`
    /// for a 5xx and `InvalidRequest` else.
    fn of(status: StatusCode) -> Self {
        [
            Self::Unauthorized,
            Self::Forbidden,
            Self::NotFound,
            Self::BadRequest,
            Self::Conflict,
            Self::MethodNotAllowed,
        ]
        .into_iter()
        .find(|code| code.status() == status)
        .unwrap_or(if status.is_server_error() {
            Self::Internal
        } else {
            Self::InvalidRequest
        })
    }
}

/// Body of every error answer.
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct ErrorResponse {
    error: String,
    code: ErrorCode,
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let unauthorized = matches!(&self, Self::Unauthorized);
        let forbidden = matches!(&self, Self::Forbidden);
        let not_found = matches!(&self, Self::NotFound);
        let bad_request = matches!(&self, Self::BadRequest(_));
        let conflict = matches!(&self, Self::Conflict(_));
        if !unauthorized && !forbidden && !not_found && !bad_request && !conflict {
            error!(error = %self, "auth service request failed");
        }
        let (code, message) = match self {
            Self::Unauthorized => (ErrorCode::Unauthorized, "unauthorized".to_string()),
            Self::Forbidden => (ErrorCode::Forbidden, "forbidden".to_string()),
            Self::NotFound => (ErrorCode::NotFound, "not found".to_string()),
            Self::BadRequest(message) => (ErrorCode::BadRequest, message),
            Self::Conflict(message) => (ErrorCode::Conflict, message),
            _ => (ErrorCode::Internal, "internal server error".to_string()),
        };
        let body = ErrorResponse {
            error: message,
            code,
        };
        (code.status(), Json(body)).into_response()
    }
}
