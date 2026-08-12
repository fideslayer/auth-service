use axum::{body::Body, http::Request};
use tower::ServiceExt;

use super::{
    support_tests::{request_with_service_key, response_body, valid_claims},
    tokens_tests::token,
    workspaces_fga_tests::app_with_fga,
};

#[tokio::test]
async fn default_workspace_provisioning_is_idempotent_and_replays_the_owner_tuple_write() {
    let (app, calls) = app_with_fga().await;
    let token = token(valid_claims());
    let first = app
        .clone()
        .oneshot(request_with_service_key(
            Request::post("/v1/workspaces/default")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("first");
    let first_body = response_body(first).await;
    assert_eq!(first_body["created"], true);
    let second = app
        .oneshot(request_with_service_key(
            Request::post("/v1/workspaces/default")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("second");
    let second_body = response_body(second).await;
    assert_eq!(second_body["created"], false);
    assert_eq!(
        first_body["workspace"]["id"],
        second_body["workspace"]["id"]
    );
    assert_eq!(
        calls
            .lock()
            .expect("calls lock")
            .iter()
            .filter(|call| call.get("writes").is_some())
            .count(),
        2
    );
}
