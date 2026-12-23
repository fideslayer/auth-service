//! The [`ErrorResponse`] body for the error answers that the framework writes.

use axum::{
    body::to_bytes,
    http::header,
    response::{IntoResponse, Response},
    Json,
};
use tracing::{warn, Span};

use super::{ErrorCode, ErrorResponse};

/// Gives an error answer that the framework wrote as plain text (rejected
/// request, unknown route, wrong method) the same [`ErrorResponse`]. The status,
/// the other headers and the text stay.
pub(crate) async fn framework_error(response: Response) -> Response {
    let status = response.status();
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value == "application/json");
    if !(status.is_client_error() || status.is_server_error()) || is_json {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let text = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            Span::current().record("otel.status_code", "ERROR");
            warn!(%error, "could not read the text of an error answer");
            String::new()
        }
    };
    let error = if text.is_empty() {
        status.canonical_reason().unwrap_or("error").to_lowercase()
    } else {
        text
    };
    let code = ErrorCode::of(status);
    let (json, body) = Json(ErrorResponse { error, code })
        .into_response()
        .into_parts();
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.extend(json.headers);
    Response::from_parts(parts, body)
}
