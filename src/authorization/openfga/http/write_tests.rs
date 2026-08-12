use std::sync::{Arc, Mutex};

use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::*;

#[derive(Clone)]
struct WriteState {
    payloads: Arc<Mutex<Vec<Value>>>,
}

async fn write_handler(State(state): State<WriteState>, Json(payload): Json<Value>) -> Json<Value> {
    state.payloads.lock().expect("payloads lock").push(payload);
    Json(json!({}))
}

async fn duplicate_tuple_handler() -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({
            "code": "write_failed_due_to_invalid_input",
            "message": "cannot write a tuple which already exists"
        })),
    )
}

async fn openfga_server(app: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind OpenFGA server");
    let api_url = format!(
        "http://{}/api/",
        listener.local_addr().expect("server address")
    );
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("serve OpenFGA server");
    });
    api_url
}

#[tokio::test]
async fn write_posts_payload_to_store_write_endpoint() {
    let payloads = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/api/stores/store/write", post(write_handler))
        .with_state(WriteState {
            payloads: payloads.clone(),
        });
    let api_url = openfga_server(app).await;

    let payload = json!({"writes": {"tuple_keys": []}});
    write(&reqwest::Client::new(), &api_url, "store", payload.clone())
        .await
        .expect("write request succeeds");

    assert_eq!(*payloads.lock().expect("payloads lock"), vec![payload]);
}

#[tokio::test]
async fn write_treats_existing_tuple_error_as_success() {
    let api_url = openfga_server(
        Router::new().route("/api/stores/store/write", post(duplicate_tuple_handler)),
    )
    .await;

    write(&reqwest::Client::new(), &api_url, "store", json!({}))
        .await
        .expect("duplicate tuple is idempotent");
}
