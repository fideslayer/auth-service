//! The [`ErrorResponse`] body for the error answers that the framework writes.

use axum::{
    body::to_bytes,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use tracing::{warn, Span};

use super::{ErrorCode, ErrorResponse};

/// The `error` text when the framework gave none that can be read.
const NO_REASON: &str = "The service could not tell why this request failed. \
                         Send it again, and report it if it fails again.";

/// Gives a request that the framework rejected in plain text the
/// [`ErrorResponse`] body. The status and the other headers stay, and `error`
/// is the framework's text, or [`NO_REASON`]. A 404 or 405 of the router is not
/// a documented answer and passes unchanged.
pub(crate) async fn framework_error(response: Response) -> Response {
    let status = response.status();
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value == "application/json");
    let is_router_answer = matches!(
        status,
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED
    );
    if !(status.is_client_error() || status.is_server_error()) || is_json || is_router_answer {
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
        NO_REASON.to_string()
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
