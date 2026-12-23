use axum::{
    body::{to_bytes, Body, Bytes},
    http::{Request, StatusCode},
    middleware::map_response,
    response::Response,
    routing::get,
    Router,
};
use opentelemetry::trace::Status;
use tower_http::trace::TraceLayer;

use super::framework_error;
use crate::{
    telemetry::{record_response, request_span},
    telemetry_tests::exported_span,
};

#[tokio::test]
async fn framework_answers_use_the_code_of_their_status() {
    for (status, code) in [
        (StatusCode::UNAUTHORIZED, "unauthorized"),
        (StatusCode::FORBIDDEN, "forbidden"),
        (StatusCode::CONFLICT, "conflict"),
        (StatusCode::PAYLOAD_TOO_LARGE, "invalid_request"),
        (StatusCode::BAD_GATEWAY, "internal"),
    ] {
        let mut response = Response::new(Body::from("text"));
        *response.status_mut() = status;
        let response = framework_error(response).await;
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["code"], code, "{status}");
    }
}

#[tokio::test]
async fn an_answer_with_no_text_names_the_cause_of_its_status() {
    for (status, error) in [
        (
            StatusCode::PAYLOAD_TOO_LARGE,
            "The service rejected this request: payload too large. Correct the request first.",
        ),
        (
            StatusCode::BAD_GATEWAY,
            "The service failed on this request: bad gateway. Report it with the trace_id.",
        ),
    ] {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = status;

        let response = framework_error(response).await;

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["error"], error);
    }
}

#[tokio::test]
async fn unreadable_error_text_marks_the_request_span_as_error() {
    let app = Router::new()
        .route(
            "/broken",
            get(|| async {
                let text = futures_util::stream::once(std::future::ready(Err::<Bytes, _>(
                    std::io::Error::other("broken body"),
                )));
                (StatusCode::BAD_REQUEST, Body::from_stream(text))
            }),
        )
        .layer(map_response(framework_error))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_response(record_response),
        );
    let request = Request::get("/broken").body(Body::empty()).unwrap();

    let span = exported_span(app, request).await;

    assert!(matches!(span.status, Status::Error { .. }));
}
