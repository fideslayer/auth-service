use std::{sync::Arc, time::Duration};

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use chrono::{Duration as ChronoDuration, Utc};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};
use tower::ServiceExt;

use super::router;
use crate::config::Settings;

const ISSUER: &str = "https://issuer.example/";
const AUDIENCE: &str = "audience";
const KID: &str = "integration-test-key";
const SERVICE_KEY: &str = "service-test-key";
const SECRET: &[u8] = b"integration-test-secret-with-enough-entropy";
const JWKS_KEY: &str = "aW50ZWdyYXRpb24tdGVzdC1zZWNyZXQtd2l0aC1lbm91Z2gtZW50cm9weQ";

fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        issuer: ISSUER.to_string(),
        audience: AUDIENCE.to_string(),
        jwks_url: "https://issuer.example/.well-known/jwks.json".to_string(),
        jwks_json: Some(
            json!({
                "keys": [{
                    "kty": "oct",
                    "kid": KID,
                    "alg": "HS256",
                    "k": JWKS_KEY
                }]
            })
            .to_string(),
        ),
        algorithm: "HS256".to_string(),
        service_api_key: "service-test-key".to_string(),
        management_client_id: Some("client".to_string()),
        management_client_secret: Some("secret".to_string()),
        management_audience: None,
        jwks_cache_ttl: Duration::from_secs(300),
        jwks_request_timeout: Duration::from_secs(5),
    }
}

fn token(mut claims: Value) -> String {
    let object = claims.as_object_mut().expect("claims object");
    object
        .entry("sub")
        .or_insert_with(|| json!("auth0|integration"));
    object.entry("aud").or_insert_with(|| json!(AUDIENCE));
    object.entry("iss").or_insert_with(|| json!(ISSUER));
    object
        .entry("exp")
        .or_insert_with(|| json!((Utc::now() + ChronoDuration::minutes(5)).timestamp()));
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    encode(&header, &claims, &EncodingKey::from_secret(SECRET)).expect("integration JWT")
}

fn request_with_service_key(mut request: Request<Body>) -> Request<Body> {
    request
        .headers_mut()
        .insert("x-auth-service-key", SERVICE_KEY.parse().unwrap());
    request
}

async fn response_body(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    serde_json::from_slice(&body).expect("JSON response")
}

fn authorize_body() -> Body {
    Body::from(
        json!({
            "action": "run",
            "resource": {
                "resource_type": "flow",
                "resource_id": "flow_1",
                "workspace_id": "workspace_1"
            }
        })
        .to_string(),
    )
}

fn valid_claims() -> Value {
    json!({
        "email": "integration@example.com",
        "email_verified": true,
        "https://fideslayer.com/workspace_ids": ["workspace_1"],
        "https://fideslayer.com/clearance": "restricted",
        "https://fideslayer.com/account_status": "active",
        "https://fideslayer.com/mfa_verified": true
    })
}

#[tokio::test]
async fn health_endpoint_returns_public_contract() {
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"ok": true, "service": "fideslayer-auth-service"})
    );
}

#[tokio::test]
async fn health_endpoint_rejects_wrong_method() {
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(Request::post("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn private_endpoints_reject_wrong_method() {
    for path in ["/v1/verify", "/v1/authorize"] {
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::METHOD_NOT_ALLOWED,
            "path: {path}"
        );
    }
}

#[tokio::test]
async fn verify_endpoint_rejects_missing_and_invalid_service_key() {
    for service_key in [None, Some("wrong-key")] {
        let mut request = Request::post("/v1/verify").body(Body::empty()).unwrap();
        if let Some(key) = service_key {
            request
                .headers_mut()
                .insert("x-auth-service-key", key.parse().unwrap());
        }
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn verify_endpoint_rejects_missing_and_malformed_bearer_tokens() {
    for authorization in [None, Some("Basic not-a-bearer"), Some("Bearer ")] {
        let mut request = Request::post("/v1/verify")
            .header("x-auth-service-key", SERVICE_KEY)
            .body(Body::empty())
            .unwrap();
        if let Some(value) = authorization {
            request
                .headers_mut()
                .insert("authorization", value.parse().unwrap());
        }
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn verify_endpoint_projects_verified_principal() {
    let token_value = token(valid_claims());
    let request = Request::post("/v1/verify")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {token_value}"))
        .body(Body::empty())
        .unwrap();
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({
            "user_id": "auth0|integration",
            "auth0_sub": "auth0|integration",
            "email": "integration@example.com",
            "email_verified": true,
            "workspace_ids": ["workspace_1"],
            "department": null,
            "plan": null,
            "clearance": "restricted",
            "account_status": "active",
            "mfa_verified": true
        })
    );
}

#[tokio::test]
async fn verify_endpoint_rejects_invalid_signature_issuer_audience_expiration_and_algorithm() {
    let cases = [
        (
            "signature",
            token_with_secret(valid_claims(), b"wrong-secret"),
        ),
        ("issuer", token(json!({"iss": "https://wrong.example/"}))),
        ("audience", token(json!({"aud": "wrong-audience"}))),
        (
            "expiration",
            token(json!({"exp": (Utc::now() - ChronoDuration::minutes(5)).timestamp()})),
        ),
        (
            "algorithm",
            token_with_algorithm(valid_claims(), Algorithm::HS384),
        ),
        ("missing_sub", token_without_sub()),
    ];

    for (name, bearer) in cases {
        let request = Request::post("/v1/verify")
            .header("x-auth-service-key", SERVICE_KEY)
            .header("authorization", format!("Bearer {bearer}"))
            .body(Body::empty())
            .unwrap();
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "case: {name}");
    }
}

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
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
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
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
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
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response_body(response).await,
        json!({"allow": true, "policy_id": "fideslayer.abac.v1", "reason_code": "policy_allowed"})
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
            "workspace_membership_required",
            json!({"https://fideslayer.com/workspace_ids": ["other-workspace"]}),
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
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "case: {reason}");
        let body = response_body(response).await;
        assert_eq!(body["allow"], false, "case: {reason}");
        assert_eq!(body["reason_code"], reason, "case: {reason}");
    }
}

#[tokio::test]
async fn authorize_endpoint_rejects_malformed_json_and_missing_resource_fields() {
    let requests = [
        (Body::from("{not-json"), StatusCode::BAD_REQUEST),
        (
            Body::from(json!({"action": "run", "resource": {"resource_type": "flow"}}).to_string()),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ];

    for (body, expected_status) in requests {
        let request = Request::post("/v1/authorize")
            .header("x-auth-service-key", SERVICE_KEY)
            .header("content-type", "application/json")
            .body(body)
            .unwrap();
        let response = router(Arc::new(settings()), reqwest::Client::new())
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), expected_status);
    }
}

fn merge_object(target: &mut Value, overrides: Value) {
    if let (Some(target), Some(overrides)) = (target.as_object_mut(), overrides.as_object()) {
        for (key, value) in overrides {
            if let (Some(target_child), Some(overrides_child)) =
                (target.get_mut(key), value.as_object())
            {
                merge_object(target_child, Value::Object(overrides_child.clone()));
            } else {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}

fn token_without_sub() -> String {
    let claims = json!({
        "aud": AUDIENCE,
        "iss": ISSUER,
        "exp": (Utc::now() + ChronoDuration::minutes(5)).timestamp()
    });
    encode(
        &Header {
            alg: Algorithm::HS256,
            kid: Some(KID.to_string()),
            ..Header::default()
        },
        &claims,
        &EncodingKey::from_secret(SECRET),
    )
    .expect("integration JWT")
}

fn token_with_secret(claims: Value, secret: &[u8]) -> String {
    encode(
        &Header {
            alg: Algorithm::HS256,
            kid: Some(KID.to_string()),
            ..Header::default()
        },
        &claims_with_defaults(claims),
        &EncodingKey::from_secret(secret),
    )
    .expect("integration JWT")
}

fn token_with_algorithm(claims: Value, algorithm: Algorithm) -> String {
    let mut header = Header::new(algorithm);
    header.kid = Some(KID.to_string());
    encode(
        &header,
        &claims_with_defaults(claims),
        &EncodingKey::from_secret(SECRET),
    )
    .expect("integration JWT")
}

fn claims_with_defaults(mut claims: Value) -> Value {
    let object = claims.as_object_mut().expect("claims object");
    object
        .entry("sub")
        .or_insert_with(|| json!("auth0|integration"));
    object.entry("aud").or_insert_with(|| json!(AUDIENCE));
    object.entry("iss").or_insert_with(|| json!(ISSUER));
    object
        .entry("exp")
        .or_insert_with(|| json!((Utc::now() + ChronoDuration::minutes(5)).timestamp()));
    claims
}
