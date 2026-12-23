use std::{
    io::Write,
    sync::{Arc, Mutex},
};

use axum::{body::to_bytes, response::IntoResponse};
use opentelemetry::trace::{TraceContextExt as _, TracerProvider as _};
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_opentelemetry::OpenTelemetrySpanExt as _;
use tracing_subscriber::layer::SubscriberExt as _;

use super::ServiceError;

/// Log output kept in memory.
#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn trace_id(response: axum::response::Response) -> String {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    body["trace_id"].as_str().expect("trace_id").to_string()
}

#[tokio::test]
async fn without_telemetry_the_log_line_of_an_error_holds_its_code() {
    for error in [
        ServiceError::Unauthorized,
        ServiceError::Configuration("missing".to_string()),
    ] {
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        let response = {
            let _guard = tracing::subscriber::set_default(subscriber);
            tracing::callsite::rebuild_interest_cache();
            error.into_response()
        };

        let id = trace_id(response).await;

        assert_eq!(id.len(), 32, "{id}");
        let log = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(log.contains(&format!("trace_id={id}")), "{log}");
    }
}

#[tokio::test]
async fn with_telemetry_the_code_is_the_trace_of_the_request() {
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let (response, expected) = {
        let _guard = tracing::subscriber::set_default(subscriber);
        tracing::callsite::rebuild_interest_cache();
        let span = tracing::info_span!("request");
        let _entered = span.enter();
        let expected = span.context().span().span_context().trace_id();
        (ServiceError::NotFound.into_response(), expected.to_string())
    };

    assert_eq!(trace_id(response).await, expected);
}
