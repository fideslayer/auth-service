//! CORS for browser calls, and the one log line for a refused preflight.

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
        ]);
    // The later layer is the outer one, so it reads what the CORS layer answered.
    router.layer(cors).layer(from_fn(log_refused_preflight))
}

/// Logs a preflight that the answer does not allow. Header names and the origin only.
async fn log_refused_preflight(request: Request, next: Next) -> Response {
    let asked = request.headers();
    let (true, Some(origin), Some(method)) = (
        request.method() == Method::OPTIONS,
        asked.get(header::ORIGIN).cloned(),
        asked.get(header::ACCESS_CONTROL_REQUEST_METHOD).cloned(),
    ) else {
        return next.run(request).await;
    };
    let headers = asked.get(header::ACCESS_CONTROL_REQUEST_HEADERS).cloned();
    let (origin, method) = (bounded(&origin), bounded(&method));
    let headers = headers.as_ref().map(bounded).unwrap_or_default();
    let mut response = next.run(request).await;

    let answer = response.headers();
    let reason = if !answer.contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN) {
        "origin"
    } else if !allows(answer, header::ACCESS_CONTROL_ALLOW_METHODS, &method) {
        "method"
    } else if !allows(answer, header::ACCESS_CONTROL_ALLOW_HEADERS, &headers) {
        "headers"
    } else {
        return response;
    };
    let (trace_id, span_id) = current_trace_ids();
    warn!(
        reason,
        origin,
        requested_method = method,
        requested_headers = headers,
        trace_id,
        span_id,
        "CORS preflight refused"
    );
    // The browser hides the answer from the page; developer tools still show the trace code.
    if let Some(Ok(value)) = trace_id.map(|id| HeaderValue::from_str(&id)) {
        response.headers_mut().insert("x-trace-id", value);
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
