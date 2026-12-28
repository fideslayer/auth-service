use axum::{body::to_bytes, body::Body, http::Request, routing::get, Router};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use tower::ServiceExt;
use tower_http::trace::TraceLayer;
use tracing_subscriber::layer::SubscriberExt;

use super::{error::ServiceError, request_span::request_span};

async fn deny() -> Result<(), ServiceError> {
    Err(ServiceError::AccountSuspended)
}

#[tokio::test]
async fn error_body_carries_the_request_span_trace_id() {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _guard = tracing::subscriber::set_default(subscriber);
    let app = Router::new()
        .route("/deny", get(deny))
        .layer(TraceLayer::new_for_http().make_span_with(request_span));

    let response = app
        .oneshot(Request::get("/deny").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    provider.force_flush().unwrap();
    let spans = exporter.get_finished_spans().unwrap();

    assert_eq!(spans.len(), 1);
    assert_eq!(
        body["trace_id"],
        serde_json::json!(spans[0].span_context.trace_id().to_string())
    );
}

#[tokio::test]
async fn each_forbidden_cause_has_its_own_message_and_hint() {
    for (error, message, hint) in [
        (
            ServiceError::AccountSuspended,
            "account suspended",
            "Your account is suspended. Contact support to restore it.",
        ),
        (
            ServiceError::ServiceKeyRequired,
            "service key required",
            "Send the x-auth-service-key header with a machine token, or sign in as a person.",
        ),
    ] {
        let response = axum::response::IntoResponse::into_response(error);
        assert_eq!(response.status(), axum::http::StatusCode::FORBIDDEN);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(body["error"], message);
        assert_eq!(body["hint"], hint);
    }
}
