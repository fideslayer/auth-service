//! Unknown paths and methods answer with the JSON error body.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use tower::ServiceExt;

use super::{browser_access_tests::app, support_tests::response_body};

#[tokio::test]
async fn unknown_path_and_wrong_method_get_the_json_error_body() {
    for (method, uri, status) in [
        (Method::GET, "/v1/no-such-route", StatusCode::NOT_FOUND),
        (
            Method::DELETE,
            "/v1/workspaces",
            StatusCode::METHOD_NOT_ALLOWED,
        ),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), status);
        let body = response_body(response).await;
        assert!(body["error"].is_string());
        assert!(body["trace_id"].is_string());
    }
}
