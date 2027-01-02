use std::sync::{Arc, Mutex};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use tower::ServiceExt;
use tower_http::trace::TraceLayer;

use super::request_span::request_span;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn handle() -> &'static str {
    tracing::info!("handled");
    "ok"
}

async fn unknown() -> StatusCode {
    tracing::info!("unknown route");
    StatusCode::NOT_FOUND
}

#[tokio::test]
async fn request_span_does_not_log_the_query_string() {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let app = Router::new()
        .route("/handle", get(handle))
        .layer(TraceLayer::new_for_http().make_span_with(request_span));

    let response = app
        .oneshot(
            Request::get("/handle?token=secret-value")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), 200);
    let log = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("handled"), "no event logged: {log}");
    assert!(!log.contains("secret-value"), "query string logged: {log}");
}

#[tokio::test]
async fn unknown_route_logs_unmatched_without_the_query_string() {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let app = Router::new()
        .route("/handle", get(handle))
        .fallback(unknown)
        .layer(TraceLayer::new_for_http().make_span_with(request_span));

    let response = app
        .oneshot(
            Request::get("/no-such-route?token=secret-value")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), 404);
    let log = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("unmatched"), "unmatched route not logged: {log}");
    assert!(!log.contains("secret-value"), "query string logged: {log}");
    assert!(!log.contains("/no-such-route"), "request path logged: {log}");
}
