//! The body of an error answer, and the trace code that leads to its log line.

use std::fmt::Display;

use axum::http::StatusCode;
use serde::Serialize;
use tracing::{error, warn};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::request_span::current_span_context;

/// Stable, machine-readable kind of an error answer.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ErrorCode {
    Unauthorized,
    Forbidden,
    NotFound,
    BadRequest,
    Conflict,
    InvalidRequest,
    Internal,
}

impl ErrorCode {
    /// The code of `status`.
    fn of(status: StatusCode) -> Self {
        match status {
            StatusCode::UNAUTHORIZED => Self::Unauthorized,
            StatusCode::FORBIDDEN => Self::Forbidden,
            StatusCode::NOT_FOUND => Self::NotFound,
            StatusCode::BAD_REQUEST => Self::BadRequest,
            StatusCode::CONFLICT => Self::Conflict,
            _ if status.is_server_error() => Self::Internal,
            _ => Self::InvalidRequest,
        }
    }
}

/// Body of the error answers that the contract documents.
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct ErrorResponse {
    error: String,
    code: ErrorCode,
    /// Finds the log line of this error, and its trace when telemetry is on.
    trace_id: String,
}

impl ErrorResponse {
    /// Builds the body and writes the log line that holds the same `trace_id`.
    /// `cause` is logged for a server failure only, because the text of a
    /// rejected request can quote the request.
    pub(super) fn new(status: StatusCode, error: String, cause: &dyn Display) -> Self {
        let trace_id = current_span_context().map_or_else(
            || Uuid::new_v4().simple().to_string(),
            |context| context.trace_id().to_string(),
        );
        let code = ErrorCode::of(status);
        if status.is_server_error() {
            error!(%trace_id, error = %cause, "auth service request failed");
        } else {
            let status = status.as_u16();
            warn!(%trace_id, status, ?code, "auth service rejected a request");
        }
        Self {
            error,
            code,
            trace_id,
        }
    }
}
