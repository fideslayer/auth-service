use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

use super::{
    support_tests::{
        app, authorize_body, merge_object, request_with_service_key, response_body, valid_claims,
        SERVICE_KEY,
    },
    tokens_tests::token,
};

#[tokio::test]
async fn authorize_endpoint_rejects_missing_or_invalid_service_key() {
    for service_key in [None, Some("wrong-key")] {
        let mut request = Request::post("/v1/authorize")
            .header("content-type", "application/json")
            .body(authorize_body())
            .unwrap();
        if let Some(key) = service_key {
            request
                .headers_mut()
                .insert("x-auth-service-key", key.parse().unwrap());
        }
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn authorize_endpoint_rejects_missing_or_invalid_bearer_token() {
    for authorization in [None, Some("Bearer invalid")] {
        let mut request = Request::post("/v1/authorize")
            .header("x-auth-service-key", SERVICE_KEY)
            .header("content-type", "application/json")
            .body(authorize_body())
            .unwrap();
        if let Some(value) = authorization {
            request
                .headers_mut()
                .insert("authorization", value.parse().unwrap());
        }
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn authorize_endpoint_returns_allow_decision_for_valid_subject_and_resource() {
    let request = request_with_service_key(
        Request::post("/v1/authorize")
            .header("authorization", format!("Bearer {}", token(valid_claims())))
            .header("content-type", "application/json")
            .body(authorize_body())
            .unwrap(),
    );
    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"allow": true, "policy_id": "fideslayer.abac.v1", "reason_code": "policy_allowed", "user_id": "auth0|integration"})
    );
}

#[tokio::test]
async fn authorize_endpoint_returns_expected_abac_denials() {
    let cases = [
        (
            "subject_inactive",
            json!({"https://fideslayer.com/account_status": "suspended"}),
            json!({}),
        ),
        (
            "insufficient_clearance",
            json!({"https://fideslayer.com/clearance": "public"}),
            json!({"resource": {"classification": "confidential"}}),
        ),
        (
            "mfa_required",
            json!({"https://fideslayer.com/mfa_verified": false}),
            json!({"context": {"mfa_required": true}}),
        ),
        (
            "production_change_requires_restricted_mfa",
            json!({"https://fideslayer.com/clearance": "confidential"}),
            json!({"resource": {"environment": "production"}}),
        ),
    ];

    for (reason, claim_overrides, request_overrides) in cases {
        let mut claims = valid_claims();
        merge_object(&mut claims, claim_overrides);
        let mut body = json!({
            "action": "run",
            "resource": {
                "resource_type": "flow",
                "resource_id": "flow_1",
                "workspace_id": "workspace_1"
            }
        });
        merge_object(&mut body, request_overrides);
        let request = request_with_service_key(
            Request::post("/v1/authorize")
                .header("authorization", format!("Bearer {}", token(claims)))
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        );
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "case: {reason}");
        let body = response_body(response).await;
        assert_eq!(body["allow"], false, "case: {reason}");
        assert_eq!(body["reason_code"], reason, "case: {reason}");
    }
}

#[tokio::test]
async fn authorize_endpoint_rejects_malformed_json_and_missing_resource_fields() {
    let requests = [
        ("{not-json", StatusCode::BAD_REQUEST),
        (
            r#"{"action":"run","resource":{"resource_type":"flow"}}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            r#"{"action":"arbitrary_relation","resource":{"resource_type":"flow","resource_id":"flow_1","workspace_id":"workspace_1"}}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            r#"{"action":"run","resource":{"resource_type":"flow","resource_id":"flow_1","workspace_id":"workspace_1","environment":"sandbox"}}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ];

    for (body, expected_status) in requests {
        let request = request_with_service_key(
            Request::post("/v1/authorize")
                .header("authorization", format!("Bearer {}", token(valid_claims())))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        );
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected_status);
    }
}
