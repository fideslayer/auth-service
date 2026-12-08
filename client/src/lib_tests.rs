use super::authenticated_client;
use axum::{extract::State, http::HeaderMap, response::IntoResponse, routing::get, Router};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct CapturedHeaders(Arc<Mutex<Option<HeaderMap>>>);

#[tokio::test]
async fn generated_client_forwards_auth_service_credentials_as_explicit_headers() {
    async fn health(
        State(captured): State<CapturedHeaders>,
        headers: HeaderMap,
    ) -> impl IntoResponse {
        *captured.0.lock().expect("header capture lock") = Some(headers);
        r#"{"ok":true,"service":"auth-service"}"#
    }

    let captured = CapturedHeaders::default();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener should bind");
    let address = listener.local_addr().expect("listener address");
    let app = Router::new()
        .route("/health", get(health))
        .with_state(captured.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("test server should run");
    });

    let response = authenticated_client(format!("http://{address}"), "caller-token", "service-key")
        .health()
        .await
        .expect("health response should deserialize");

    server.abort();
    assert!(response.ok);
    let headers = captured
        .0
        .lock()
        .expect("header capture lock")
        .clone()
        .expect("health endpoint should receive request headers");
    assert_eq!(
        headers
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        Some("Bearer caller-token")
    );
    assert_eq!(
        headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok()),
        Some("service-key")
    );
}
