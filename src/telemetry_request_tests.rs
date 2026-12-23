//! What the request span must not record.

use axum::{body::Body, http::Request};
use opentelemetry::Value;

use super::telemetry_tests::{attribute, exported_request_span};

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
