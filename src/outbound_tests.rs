use axum::response::IntoResponse as _;

use super::{
    error::ServiceError,
    log_buffer::LogBuffer,
    outbound::{upstream, OutboundError},
};

async fn refused() -> OutboundError {
    let error = reqwest::Client::new()
        .get("http://127.0.0.1:1/users/user-123?code=secret")
        .send()
        .await
        .unwrap_err();
    OutboundError::new(upstream::AUTH0_JWKS, error)
}

#[tokio::test]
async fn an_outbound_error_keeps_the_cause_and_drops_the_url() {
    let error = refused().await;
    let logged = format!("{error} {error:?}");
    assert!(logged.contains("Connection refused"), "{logged}");
    assert!(!logged.contains("user-123"), "{logged}");
    assert!(!logged.contains("secret"), "{logged}");
}

#[tokio::test]
async fn a_decode_error_does_not_quote_the_response_body() {
    let response = reqwest::Response::from(axum::http::Response::new("\"secret-token\""));
    let error = response.json::<u32>().await.unwrap_err();
    let logged = OutboundError::new(upstream::AUTH0_TOKEN, error).to_string();
    assert!(logged.contains("line 1"), "{logged}");
    assert!(!logged.contains("secret-token"), "{logged}");
}

#[tokio::test]
async fn a_server_error_log_names_the_upstream_as_a_field() {
    let error = ServiceError::from(refused().await);
    let (logs, _guard) = LogBuffer::capture();
    drop(error.into_response());
    let text = logs.text();
    assert!(
        text.contains(&format!("upstream=\"{}\"", upstream::AUTH0_JWKS)),
        "{text}"
    );
    assert!(text.contains("Connection refused"), "{text}");
}
