use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{
    support_tests::{request_with_service_key, response_body, valid_claims},
    tokens_tests::token,
    workspaces_fga_tests::{
        app_with_archived_fga_membership, app_with_empty_fga_memberships, app_with_fga,
    },
};

#[tokio::test]
async fn workspace_list_uses_openfga_list_objects_not_the_token_workspace_claim() {
    let (app, calls) = app_with_fga().await;
    let response = app
        .oneshot(request_with_service_key(
            Request::get("/v1/workspaces")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_body(response).await[0]["id"], "fga_from_fga");
    let calls = calls.lock().expect("calls lock");
    assert_eq!(calls[0]["relation"], "member");
    assert_eq!(calls[0]["user"], "user:61757468307c696e746567726174696f6e");
}

#[tokio::test]
async fn workspace_list_provisions_a_default_workspace_for_a_user_without_memberships() {
    let (app, calls) = app_with_empty_fga_memberships().await;
    let response = app
        .oneshot(request_with_service_key(
            Request::get("/v1/workspaces")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body.as_array().expect("workspace list").len(), 1);
    uuid::Uuid::parse_str(body[0]["id"].as_str().expect("workspace id"))
        .expect("workspace ID is a bare UUID");
    assert_eq!(
        calls
            .lock()
            .expect("calls lock")
            .iter()
            .filter(|call| call.get("writes").is_some())
            .count(),
        1
    );
}

#[tokio::test]
async fn workspace_list_provisions_a_default_workspace_for_an_archived_only_membership() {
    let (app, calls) = app_with_archived_fga_membership().await;
    let response = app
        .oneshot(request_with_service_key(
            Request::get("/v1/workspaces")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .body(Body::empty())
                .expect("request"),
        ))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_body(response).await;
    assert_eq!(body.as_array().expect("workspace list").len(), 1);
    uuid::Uuid::parse_str(body[0]["id"].as_str().expect("workspace id"))
        .expect("workspace ID is a bare UUID");
    assert_eq!(
        calls
            .lock()
            .expect("calls lock")
            .iter()
            .filter(|call| call.get("writes").is_some())
            .count(),
        1
    );
}
