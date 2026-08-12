use std::sync::{Arc, Mutex};

use axum::{extract::State, routing::post, Json, Router};
use serde_json::{json, Value};
use tokio::net::TcpListener;

use super::*;

#[derive(Clone)]
struct CheckState {
    payloads: Arc<Mutex<Vec<Value>>>,
}

async fn check_handler(State(state): State<CheckState>, Json(payload): Json<Value>) -> Json<Value> {
    state.payloads.lock().expect("payloads lock").push(payload);
    Json(json!({"allowed": true}))
}

#[tokio::test]
async fn check_posts_payload_and_returns_allowed_response() {
    let payloads = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/api/stores/store/check", post(check_handler))
        .with_state(CheckState {
            payloads: payloads.clone(),
        });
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

    let payload = json!({"tuple_key": {"relation": "viewer"}});
    let allowed = check(&reqwest::Client::new(), &api_url, "store", payload.clone())
        .await
        .expect("check request succeeds");

    assert!(allowed);
    assert_eq!(*payloads.lock().expect("payloads lock"), vec![payload]);
}
