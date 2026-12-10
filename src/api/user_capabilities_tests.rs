use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::{
    support_tests::{app, response_body, valid_claims},
    tokens_tests::token,
};

#[tokio::test]
async fn signed_in_user_can_read_and_replace_only_their_requested_custom_agent_capabilities() {
    let bearer = token(valid_claims());
    let get = Request::get("/v1/me/custom-agent/capabilities")
        .header("authorization", format!("Bearer {bearer}"))
        .body(Body::empty())
        .expect("request");
    let app = app();
    let initial = app.clone().oneshot(get).await.expect("response");
    assert_eq!(initial.status(), StatusCode::OK);
    assert_eq!(
        response_body(initial).await,
        json!({
            "requested_capabilities": [],
            "effective_capabilities": [],
            "can_request_write": false,
            "updated_at": null
        })
    );

    let update = Request::put("/v1/me/custom-agent/capabilities")
        .header("authorization", format!("Bearer {bearer}"))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"requested_capabilities": ["read", "write"]}).to_string(),
        ))
        .expect("request");
    let updated = app.clone().oneshot(update).await.expect("response");
    assert_eq!(updated.status(), StatusCode::OK);
    let updated_body = response_body(updated).await;
    assert_eq!(
        updated_body["requested_capabilities"],
        json!(["read", "write"])
    );
    assert_eq!(updated_body["effective_capabilities"], json!(["read"]));
    assert_eq!(updated_body["can_request_write"], false);
    assert!(updated_body["updated_at"].as_str().is_some());

    let after = Request::get("/v1/me/custom-agent/capabilities")
        .header("authorization", format!("Bearer {bearer}"))
        .body(Body::empty())
        .expect("request");
    let after_body = response_body(app.oneshot(after).await.expect("response")).await;
    assert_eq!(
        after_body["requested_capabilities"],
        json!(["read", "write"])
    );
    assert_eq!(after_body["effective_capabilities"], json!(["read"]));
    assert_eq!(after_body["can_request_write"], false);
    assert_eq!(after_body["updated_at"], updated_body["updated_at"]);
}

#[tokio::test]
async fn custom_agent_capability_profile_rejects_unsupported_and_duplicate_capabilities() {
    let unsupported = Request::put("/v1/me/custom-agent/capabilities")
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"requested_capabilities": ["admin"]}).to_string(),
        ))
        .expect("request");
    assert_eq!(
        app().oneshot(unsupported).await.expect("response").status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let duplicate = Request::put("/v1/me/custom-agent/capabilities")
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"requested_capabilities": ["read", "read"]}).to_string(),
        ))
        .expect("request");
    assert_eq!(
        app().oneshot(duplicate).await.expect("response").status(),
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn custom_agent_capability_profile_rejects_requests_missing_requested_capabilities() {
    let missing_field = Request::put("/v1/me/custom-agent/capabilities")
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .header("content-type", "application/json")
        .body(Body::from(json!({}).to_string()))
        .expect("request");
    assert_eq!(
        app()
            .oneshot(missing_field)
            .await
            .expect("response")
            .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn custom_agent_capability_profile_rejects_unauthenticated_requests() {
    for method in ["GET", "PUT"] {
        let mut builder = Request::builder()
            .method(method)
            .uri("/v1/me/custom-agent/capabilities");
        if method == "PUT" {
            builder = builder.header("content-type", "application/json");
        }
        let request_body = if method == "PUT" {
            json!({"requested_capabilities": []}).to_string()
        } else {
            String::new()
        };
        let request = builder.body(Body::from(request_body)).expect("request");
        assert_eq!(
            app().oneshot(request).await.expect("response").status(),
            StatusCode::UNAUTHORIZED
        );
    }
}
