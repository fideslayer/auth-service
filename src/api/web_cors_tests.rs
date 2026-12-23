use axum::{body::Body, http::header, http::Request, routing::put, Router};
use tower::ServiceExt;
use tracing::Instrument;

use super::*;
use crate::{log_capture::capture_logs, trace_ids::current_trace_ids};

const ORIGIN: &str = "https://app.example.test";

/// Sends one preflight inside a request span; returns the answer, the logs and the trace id.
async fn preflight(origin: &str, method: &str, headers: &str) -> (Response, String, String) {
    let (logs, _guard) = capture_logs();
    let app = apply(
        Router::<()>::new().route("/it", put(|| async {})),
        &[HeaderValue::from_static(ORIGIN)],
    );
    let request = Request::options("/it")
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, method)
        .header(header::ACCESS_CONTROL_REQUEST_HEADERS, headers)
        .header(header::AUTHORIZATION, "Bearer secret-token")
        .body(Body::empty())
        .unwrap();
    let span = tracing::info_span!("request");
    let trace_id = span.in_scope(|| current_trace_ids().0).unwrap();
    let response = app.oneshot(request).instrument(span).await.unwrap();
    (response, logs.text(), trace_id)
}

#[tokio::test]
async fn a_refused_preflight_is_logged_once_with_its_trace() {
    for (origin, method, headers, reason) in [
        (
            "https://evil.example.test",
            "PUT",
            "authorization",
            "origin",
        ),
        (ORIGIN, "TRACE", "authorization", "method"),
        (ORIGIN, "PUT", "authorization,x-other", "headers"),
    ] {
        let (response, logs, trace_id) = preflight(origin, method, headers).await;
        assert_eq!(logs.matches("CORS preflight refused").count(), 1, "{logs}");
        for field in [reason, origin, method, headers, &trace_id, "span_id="] {
            assert!(logs.contains(field), "{field}: {logs}");
        }
        assert!(!logs.contains("secret-token"), "{logs}");
        assert_eq!(response.headers()["x-trace-id"], trace_id.as_str());
    }
}

#[tokio::test]
async fn an_allowed_preflight_logs_nothing() {
    let (response, logs, _) = preflight(ORIGIN, "PUT", "Authorization, traceparent").await;
    assert!(!logs.contains("refused"), "{logs}");
    assert!(!response.headers().contains_key("x-trace-id"));
}

#[tokio::test]
async fn a_long_header_list_is_cut_in_the_log() {
    let long = "x".repeat(5000);
    let (_, logs, _) = preflight(ORIGIN, "PUT", &long).await;
    assert!(
        logs.contains("refused") && logs.len() < 1000,
        "{}",
        logs.len()
    );
}

#[tokio::test]
async fn a_refused_request_without_a_preflight_is_logged_with_its_trace() {
    let (logs, _guard) = capture_logs();
    let app = apply(
        Router::<()>::new().route("/it", axum::routing::get(|| async {})),
        &[HeaderValue::from_static(ORIGIN)],
    );
    let request = Request::get("/it")
        .header(header::ORIGIN, "https://evil.example.test")
        .body(Body::empty())
        .unwrap();
    let span = tracing::info_span!("request");
    let trace_id = span.in_scope(|| current_trace_ids().0).unwrap();
    let response = app.oneshot(request).instrument(span).await.unwrap();
    let logs = logs.text();
    assert_eq!(logs.matches("CORS preflight refused").count(), 1, "{logs}");
    assert!(
        logs.contains("reason=origin") && logs.contains(&trace_id),
        "{logs}"
    );
    assert_eq!(response.headers()["x-trace-id"], trace_id.as_str());
}
