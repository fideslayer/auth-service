use std::{sync::Arc, time::Duration};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::*;

fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        issuer: "https://issuer.example/".to_string(),
        audience: "audience".to_string(),
        jwks_url: "https://issuer.example/.well-known/jwks.json".to_string(),
        jwks_json: Some("{\"keys\":[]}".to_string()),
        algorithm: "HS256".to_string(),
        service_api_key: "service-key".to_string(),
        management_client_id: Some("client".to_string()),
        management_client_secret: Some("secret".to_string()),
        management_audience: None,
        jwks_cache_ttl: Duration::from_secs(300),
        jwks_request_timeout: Duration::from_secs(5),
    }
}

#[tokio::test]
async fn health_route_is_public() {
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn authorize_route_requires_service_key() {
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(
            Request::post("/v1/authorize")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"action":"run","resource":{"resource_type":"flow","resource_id":"flow_1","workspace_id":"workspace_1"}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn verify_route_requires_service_key() {
    let response = router(Arc::new(settings()), reqwest::Client::new())
        .oneshot(Request::post("/v1/verify").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
