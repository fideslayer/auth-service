//! The inbound HTTP server span, its response status and its trace id.

use std::time::Duration;

use axum::{
    extract::MatchedPath,
    http::{HeaderName, HeaderValue, Request, Response},
    middleware::map_response,
    Router,
};
use opentelemetry::{
    global,
    trace::{SpanContext, TraceContextExt as _, TraceState},
    Context,
};
use opentelemetry_http::HeaderExtractor;
use tower_http::trace::{DefaultOnResponse, OnResponse, TraceLayer};
use tracing::{field::Empty, info_span, Span};
use tracing_opentelemetry::OpenTelemetrySpanExt as _;

const TRACERESPONSE: HeaderName = HeaderName::from_static("traceresponse");

/// Traces every request of `app` and returns its trace in the `traceresponse` header.
pub(crate) fn trace_requests(app: Router) -> Router {
    app.layer(map_response(add_traceresponse)).layer(
        TraceLayer::new_for_http()
            .make_span_with(request_span)
            .on_response(record_response),
    )
}

/// The trace of the current request; `None` when tracing is not exported.
pub(crate) fn current_span_context() -> Option<SpanContext> {
    let context = Span::current().context().span().span_context().clone();
    context.is_valid().then_some(context)
}

async fn add_traceresponse(mut response: axum::response::Response) -> axum::response::Response {
    if let Some(context) = current_span_context() {
        let value = format!(
            "00-{}-{}-{:02x}",
            context.trace_id(),
            context.span_id(),
            context.trace_flags().to_u8()
        );
        let value = HeaderValue::try_from(value).expect("hex ids form a valid header value");
        response.headers_mut().insert(TRACERESPONSE, value);
    }
    response
}

/// Builds an inbound server span that starts its own trace.
///
/// The span records the route template, never the request URI: paths hold ids
/// and query strings can hold secrets. The caller's W3C context is untrusted, so
/// it is not the parent (it could write into another trace or switch off
/// sampling). Its validated ids are kept as a span link and as `caller.trace_id`,
/// without its free-form `tracestate`.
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
        span.add_link(SpanContext::new(
            caller.trace_id(),
            caller.span_id(),
            caller.trace_flags(),
            true,
            TraceState::default(),
        ));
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
