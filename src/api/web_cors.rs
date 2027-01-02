//! CORS for browser calls, and the one log line for a refused request.

use std::fmt;

use axum::{
    extract::Request,
    http::{header, HeaderMap, HeaderName, HeaderValue, Method},
    middleware::{from_fn, Next},
    response::Response,
    Router,
};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tracing::warn;

use crate::trace_ids::current_trace_ids;

/// The response header that carries the trace id of a failed or refused call.
pub(crate) const TRACE_ID_HEADER: &str = "x-trace-id";

pub(super) fn apply<S>(router: Router<S>, origins: &[HeaderValue]) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins.to_vec()))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("traceparent"),
            HeaderName::from_static("tracestate"),
        ])
        .expose_headers([HeaderName::from_static(TRACE_ID_HEADER)]);
    // The later layer is the outer one, so it reads what the CORS layer answered.
    router.layer(cors).layer(from_fn(log_refused_request))
}

/// Why the answer refused a browser request.
#[derive(Clone, Copy)]
enum Refusal {
    Origin,
    Method,
    Headers,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Origin => "origin",
            Self::Method => "method",
            Self::Headers => "headers",
        })
    }
}

/// Logs a browser request that the answer refuses. Header names and the origin only.
async fn log_refused_request(request: Request, next: Next) -> Response {
    let Some(origin) = request.headers().get(header::ORIGIN).cloned() else {
        return next.run(request).await;
    };
    let asked = request.headers();
    let preflight = request.method() == Method::OPTIONS
        && asked.contains_key(header::ACCESS_CONTROL_REQUEST_METHOD);
    let method = if preflight {
        asked
            .get(header::ACCESS_CONTROL_REQUEST_METHOD)
            .map(bounded)
            .unwrap_or_default()
    } else {
        String::new()
    };
    let headers = if preflight {
        asked
            .get(header::ACCESS_CONTROL_REQUEST_HEADERS)
            .map(bounded)
            .unwrap_or_default()
    } else {
        String::new()
    };
    let origin = bounded(&origin);
    let mut response = next.run(request).await;

    let answer = response.headers();
    let refusal = if !answer.contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN) {
        Refusal::Origin
    } else if !preflight {
        return response;
    } else if !allows(answer, header::ACCESS_CONTROL_ALLOW_METHODS, &method) {
        Refusal::Method
    } else if !allows(answer, header::ACCESS_CONTROL_ALLOW_HEADERS, &headers) {
        Refusal::Headers
    } else {
        return response;
    };
    let (trace_id, span_id) = current_trace_ids();
    warn!(
        reason = %refusal,
        origin,
        requested_method = method,
        requested_headers = headers,
        trace_id,
        span_id,
        "CORS preflight refused"
    );
    // The browser hides the answer from the page; developer tools still show the trace code.
    if let Some(Ok(value)) = trace_id.map(|id| HeaderValue::from_str(&id)) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(TRACE_ID_HEADER), value);
    }
    response
}

/// True when every comma-separated item of `asked` is in the `name` header of the answer.
fn allows(answer: &HeaderMap, name: HeaderName, asked: &str) -> bool {
    let allowed = answer.get(name).and_then(|value| value.to_str().ok());
    asked
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .all(|item| {
            allowed
                .unwrap_or_default()
                .split(',')
                .any(|entry| entry.trim().eq_ignore_ascii_case(item))
        })
}

/// The caller controls these values, so the log line has a size limit.
fn bounded(value: &HeaderValue) -> String {
    String::from_utf8_lossy(value.as_bytes())
        .chars()
        .take(200)
        .collect()
}

#[cfg(test)]
#[path = "web_cors_tests.rs"]
mod tests;
