//! What the request span must not record or trust.

use axum::{body::Body, http::Request};
use opentelemetry::{global, trace::noop::NoopTextMapPropagator, trace::SpanId, Value};
use opentelemetry_sdk::propagation::TraceContextPropagator;

use super::telemetry_tests::{attribute, exported_exchange, exported_request_span};

#[tokio::test]
async fn request_span_records_the_route_template_and_no_uri() {
    for (uri, route) in [
        ("/users/user-123?code=secret", "/users/{id}"),
        ("/missing/user-123?code=secret", "unmatched"),
    ] {
        let span = exported_request_span(Request::get(uri).body(Body::empty()).unwrap()).await;
        assert_eq!(attribute(&span, "http.route"), Some(Value::from(route)));
        let recorded = format!("{span:?}");
        assert!(!recorded.contains("user-123"), "{recorded}");
        assert!(!recorded.contains("secret"), "{recorded}");
    }
}

#[tokio::test]
async fn an_error_response_names_its_trace_in_the_body_and_header() {
    let (response, span) =
        exported_exchange(Request::get("/gone").body(Body::empty()).unwrap()).await;
    let trace_id = span.span_context.trace_id().to_string();
    let header = response.headers()["traceresponse"].to_str().unwrap();
    assert!(header.starts_with(&format!("00-{trace_id}-")), "{header}");
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        body,
        serde_json::json!({
            "error": "not found",
            "hint": "Check the path and the ids in it against the API contract.",
            "trace_id": trace_id
        })
    );
}

/// Restores the default no-op propagator, even when an assertion panics.
struct PropagatorReset;

impl Drop for PropagatorReset {
    fn drop(&mut self) {
        global::set_text_map_propagator(NoopTextMapPropagator::new());
    }
}

// One test, because the propagator is process-wide.
#[tokio::test]
async fn caller_traceparent_is_kept_only_as_a_checked_trace_id() {
    let _reset = PropagatorReset;
    global::set_text_map_propagator(TraceContextPropagator::new());
    let trace_id = "4bf92f3577b34da6a3ce929d0e0e4736";
    let span_id = "00f067aa0ba902b7";

    // Flags `00` ask for no sampling; the span must still be exported.
    for flags in ["01", "00"] {
        let span = exported_request_span(traced(&format!("00-{trace_id}-{span_id}-{flags}"))).await;
        assert_ne!(span.span_context.trace_id().to_string(), trace_id);
        assert_eq!(span.parent_span_id, SpanId::INVALID);
        assert_eq!(
            attribute(&span, "caller.trace_id"),
            Some(Value::from(trace_id))
        );
        let links: Vec<_> = span.links.iter().map(|link| &link.span_context).collect();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].trace_id().to_string(), trace_id);
        assert_eq!(links[0].span_id().to_string(), span_id);
    }

    let zero = "0".repeat(32);
    for header in [
        format!("00-{zero}-{span_id}-01"),
        format!("00-user-123-{span_id}-01"),
    ] {
        let span = exported_request_span(traced(&header)).await;
        assert_eq!(attribute(&span, "caller.trace_id"), None);
        assert!(span.links.is_empty());
    }
}

fn traced(traceparent: &str) -> Request<Body> {
    Request::get("/ok")
        .header("traceparent", traceparent)
        .body(Body::empty())
        .unwrap()
}
