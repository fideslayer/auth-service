//! The inbound HTTP server span and its response status.

use std::time::Duration;

use axum::{
    extract::MatchedPath,
    http::{Request, Response},
};
use opentelemetry::{global, trace::TraceContextExt as _, Context};
use opentelemetry_http::HeaderExtractor;
use tower_http::trace::{DefaultOnResponse, OnResponse};
use tracing::{field::Empty, info_span, Span};

/// Builds an inbound server span that starts its own trace.
///
/// The span records the route template, never the request URI: paths hold ids
/// and query strings can hold secrets. The caller's W3C context is untrusted, so
/// it is not the parent (it could write into another trace or switch off
/// sampling). Only its validated trace id is kept, as `caller.trace_id`.
pub(crate) fn request_span<B>(request: &Request<B>) -> Span {
    let span = info_span!(
        "request",
        method = %request.method(),
        version = ?request.version(),
        http.route = request.extensions().get::<MatchedPath>().map_or("unmatched", MatchedPath::as_str),
        http.response.status_code = Empty,
        otel.status_code = Empty,
        caller.trace_id = Empty,
    );
    let context = global::get_text_map_propagator(|propagator| {
        propagator.extract_with_context(&Context::new(), &HeaderExtractor(request.headers()))
    });
    let caller = context.span().span_context().clone();
    if caller.is_valid() {
        span.record(
            "caller.trace_id",
            tracing::field::display(caller.trace_id()),
        );
    }
    span
}

/// Records the response status on the request span; 5xx marks the span as an error.
///
/// 4xx stays unset, following the OpenTelemetry HTTP server convention.
pub(crate) fn record_response<B>(response: &Response<B>, latency: Duration, span: &Span) {
    let status = response.status();
    // i64, because tracing-opentelemetry exports u64 fields as strings.
    span.record("http.response.status_code", i64::from(status.as_u16()));
    if status.is_server_error() {
        span.record("otel.status_code", "ERROR");
    }
    DefaultOnResponse::default().on_response(response, latency, span);
}
