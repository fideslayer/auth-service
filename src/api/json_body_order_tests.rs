//! A caller with no credentials learns that first, even when the body is bad.

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use tower::ServiceExt;

use super::browser_access_tests::app;

#[tokio::test]
async fn bad_body_without_credentials_gets_401_not_400() {
    for (method, uri) in [
        (Method::PATCH, "/v1/workspaces/w1"),
        (Method::POST, "/v1/workspaces/w1/memberships"),
        (Method::POST, "/v1/authorize"),
        (Method::PUT, "/v1/me/custom-agent/capabilities"),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{"))
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
    }
}
