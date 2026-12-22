use axum::{body::Body, http::Request, http::StatusCode, response::Response, routing::get, Router};
use opentelemetry::{trace::Status, trace::TracerProvider as _, Value};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{error::ServiceError, request_span::trace_requests};

pub(super) async fn exported_request_span(request: Request<Body>) -> SpanData {
    exported_exchange(request).await.1
}

pub(super) async fn exported_exchange(request: Request<Body>) -> (Response, SpanData) {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _guard = tracing::subscriber::set_default(subscriber);
    let app = Router::new()
        .route("/users/{id}", get(|| async { StatusCode::OK }))
        .route("/ok", get(|| async { StatusCode::OK }))
        .route("/fail", get(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
        .route("/gone", get(|| async { ServiceError::NotFound }));
    let response = trace_requests(app).oneshot(request).await.unwrap();
    // The response body keeps the span open, so read it before the export.
    let (parts, body) = response.into_parts();
    let body = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    let response = Response::from_parts(parts, Body::from(body));
    provider.force_flush().unwrap();
    let mut spans = exporter.get_finished_spans().unwrap();
    assert_eq!(spans.len(), 1);
    (response, spans.remove(0))
}

pub(super) fn attribute(span: &SpanData, key: &str) -> Option<Value> {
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
