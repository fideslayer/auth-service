use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use opentelemetry::trace::TraceContextExt;
use serde::Serialize;
use thiserror::Error;
use tracing::{error, info, warn};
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
    /// A request body that is not the JSON the route expects; keeps axum's status (400, 413, 415 or 422).
    #[error("invalid body: {0}")]
    InvalidBody(#[from] axum::extract::rejection::JsonRejection),
    /// A path parameter that does not parse; keeps axum's status.
    #[error("invalid path: {0}")]
    InvalidPath(#[from] axum::extract::rejection::PathRejection),
    #[error("method not allowed")]
    MethodNotAllowed,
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
    /// Finds the trace and logs of this request: the trace id, or a random code logged with the error.
    trace_id: String,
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
        let not_found = matches!(&self, Self::NotFound | Self::MethodNotAllowed);
        // A path rejection can be a server fault (500), so only a 4xx one counts as the caller's.
        let bad_request = match &self {
            Self::BadRequest(_) | Self::InvalidBody(_) => true,
            Self::InvalidPath(rejection) => rejection.status().is_client_error(),
            _ => false,
        };
        let conflict = matches!(&self, Self::Conflict(_));
        // Without a recording trace, a random code still ties the body to this log line.
        let trace_id =
            current_trace_id().unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string());
        if !unauthorized && !forbidden && !not_found && !bad_request && !conflict {
            error!(error = %self, trace_id = %trace_id, "auth service request failed");
        }
        if forbidden {
            warn!(error = %self, trace_id = %trace_id, "auth service request denied");
        } else if unauthorized || not_found || bad_request || conflict {
            info!(error = %self, trace_id = %trace_id, "auth service request rejected");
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
                self.to_string(),
                Some("Your account is suspended. Contact support to restore it."),
            ),
            Self::ServiceKeyRequired => (
                StatusCode::FORBIDDEN,
                self.to_string(),
                Some("Send the x-auth-service-key header with a machine token, or sign in as a person."),
            ),
            Self::NotFound => (StatusCode::NOT_FOUND, "not found".to_string(), None),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                self.to_string(),
                Some("Use a method that the API contract lists for this path."),
            ),
            Self::InvalidPath(rejection) => (
                rejection.status(),
                rejection.body_text(),
                Some("Check the ids in the URL, then retry."),
            ),
            Self::BadRequest(message) => (
                StatusCode::BAD_REQUEST,
                message,
                Some("Fix the request as the error says, then retry."),
            ),
            Self::InvalidBody(rejection) => (
                rejection.status(),
                rejection.body_text(),
                Some("Send a JSON body with Content-Type: application/json that matches the API contract."),
            ),
            Self::Conflict(message) => (StatusCode::CONFLICT, message, None),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal server error".to_string(),
                Some("Retry later. If it repeats, contact support with the trace_id."),
            ),
        };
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
