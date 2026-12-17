use std::sync::{Arc, Mutex};

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use serde_json::Value;

pub(super) type Received = Arc<Mutex<Vec<(Option<String>, Value)>>>;

#[derive(Clone)]
pub(super) struct FakeResend {
    status: StatusCode,
    pub(super) requests: Received,
}

async fn record(
    State(fake): State<FakeResend>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> StatusCode {
    let auth = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    fake.requests.lock().unwrap().push((auth, body));
    fake.status
}

/// Starts a local stand-in for `POST /emails` and returns its base URL and request log.
pub(super) async fn start_fake_resend(status: StatusCode) -> (String, FakeResend) {
    let fake = FakeResend {
        status,
        requests: Arc::default(),
    };
    let app = Router::new()
        .route("/emails", post(record))
        .with_state(fake.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base_url, fake)
}
