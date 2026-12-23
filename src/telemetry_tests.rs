use axum::{body::Body, http::Request, http::StatusCode, routing::get, Router};
use opentelemetry::{
    global, trace::noop::NoopTextMapPropagator, trace::Status, trace::TracerProvider as _, Value,
};
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tower::ServiceExt;
use tower_http::trace::TraceLayer;
use tracing_subscriber::layer::SubscriberExt;

use super::telemetry::{record_response, request_span};

pub(crate) async fn exported_request_span(request: Request<Body>) -> SpanData {
    let app = Router::new()
        .route("/ok", get(|| async { StatusCode::OK }))
        .route("/users/{id}", get(|| async { StatusCode::OK }))
        .route("/fail", get(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_response(record_response),
        );
    exported_span(app, request).await
}

/// Sends `request` to `app` and returns the one span it exported.
pub(crate) async fn exported_span(app: Router, request: Request<Body>) -> SpanData {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _guard = tracing::subscriber::set_default(subscriber);
    app.oneshot(request).await.unwrap();
    provider.force_flush().unwrap();
    let mut spans = exporter.get_finished_spans().unwrap();
    assert_eq!(spans.len(), 1);
    spans.remove(0)
}

pub(crate) fn attribute(span: &SpanData, key: &str) -> Option<Value> {
    span.attributes
        .iter()
        .find(|kv| kv.key.as_str() == key)
        .map(|kv| kv.value.clone())
}

#[tokio::test]
async fn server_error_marks_request_span_as_error() {
    let span = exported_request_span(Request::get("/fail").body(Body::empty()).unwrap()).await;
    assert!(matches!(span.status, Status::Error { .. }));
    assert_eq!(
        attribute(&span, "http.response.status_code"),
        Some(Value::I64(500))
    );
    assert_eq!(attribute(&span, "http.route"), Some(Value::from("/fail")));
}

#[tokio::test]
async fn success_leaves_request_span_status_unset() {
    let span = exported_request_span(Request::get("/ok").body(Body::empty()).unwrap()).await;
    assert_eq!(span.status, Status::Unset);
    assert_eq!(
        attribute(&span, "http.response.status_code"),
        Some(Value::I64(200))
    );
}

#[tokio::test]
async fn client_error_leaves_request_span_status_unset() {
    let span = exported_request_span(Request::get("/missing").body(Body::empty()).unwrap()).await;
    assert_eq!(span.status, Status::Unset);
    assert_eq!(
        attribute(&span, "http.response.status_code"),
        Some(Value::I64(404))
    );
    assert_eq!(
        attribute(&span, "http.route"),
        Some(Value::from("unmatched"))
    );
}

/// Restores the default no-op propagator, even when an assertion panics.
struct PropagatorReset;

impl Drop for PropagatorReset {
    fn drop(&mut self) {
        global::set_text_map_propagator(NoopTextMapPropagator::new());
    }
}

#[tokio::test]
async fn request_span_continues_the_traceparent_trace() {
    let _reset = PropagatorReset;
    global::set_text_map_propagator(TraceContextPropagator::new());
    let trace_id = "4bf92f3577b34da6a3ce929d0e0e4736";
    let parent_span_id = "00f067aa0ba902b7";
    let request = Request::get("/ok")
        .header("traceparent", format!("00-{trace_id}-{parent_span_id}-01"))
        .body(Body::empty())
        .unwrap();
    let span = exported_request_span(request).await;
    assert_eq!(span.span_context.trace_id().to_string(), trace_id);
    assert_eq!(span.parent_span_id.to_string(), parent_span_id);
}
