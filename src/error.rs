use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use opentelemetry::trace::TraceContextExt;
use serde::Serialize;
use thiserror::Error;
use tracing::{error, warn};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use utoipa::ToSchema;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("configuration error: {0}")]
    Configuration(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("account suspended")]
    AccountSuspended,
    #[error("service key required")]
    ServiceKeyRequired,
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

/// Body of every `ServiceError` response.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    error: String,
    /// Next step for the caller. Only the errors a person can act on carry one.
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<&'static str>,
    /// Finds the trace and logs of this request. Absent when no trace is recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    trace_id: Option<String>,
}

fn current_trace_id() -> Option<String> {
    let context = tracing::Span::current().context();
    let span_context = context.span().span_context().clone();
    span_context
        .is_valid()
        .then(|| span_context.trace_id().to_string())
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let unauthorized = matches!(&self, Self::Unauthorized);
        let forbidden = matches!(
            &self,
            Self::Forbidden | Self::AccountSuspended | Self::ServiceKeyRequired
        );
        let not_found = matches!(&self, Self::NotFound);
        let bad_request = matches!(&self, Self::BadRequest(_));
        let conflict = matches!(&self, Self::Conflict(_));
        if !unauthorized && !forbidden && !not_found && !bad_request && !conflict {
            error!(error = %self, "auth service request failed");
        }
        if forbidden {
            warn!(error = %self, "auth service request denied");
        }
        let (status, message, hint) = match self {
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized".to_string(),
                Some("Sign in again, or check the credentials you send, then retry."),
            ),
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden".to_string(), None),
            Self::AccountSuspended => (
                StatusCode::FORBIDDEN,
                "account suspended".to_string(),
                Some("Your account is suspended. Contact support to restore it."),
            ),
            Self::ServiceKeyRequired => (
                StatusCode::FORBIDDEN,
                "service key required".to_string(),
                Some("Send the x-auth-service-key header with a machine token, or sign in as a person."),
            ),
            Self::NotFound => (StatusCode::NOT_FOUND, "not found".to_string(), None),
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message, None),
            Self::Conflict(message) => (StatusCode::CONFLICT, message, None),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal server error".to_string(),
                Some("Retry later. If it repeats, contact support and quote the trace_id when the response has one."),
            ),
        };
        let trace_id = current_trace_id();
        (
            status,
            Json(ErrorResponse {
                error: message,
                hint,
                trace_id,
            }),
        )
            .into_response()
    }
}
