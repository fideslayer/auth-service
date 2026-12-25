//! A local stand-in for the hosted registry, plus signing keys and token checks.

use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

use axum::{
    extract::State,
    http::{header::AUTHORIZATION, HeaderMap, Method, StatusCode, Uri},
    Router,
};
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use serde_json::Value;
use tokio::{net::TcpListener, sync::Barrier};

use crate::{api::registry_token::signing::RegistryTokenSettings, workspaces::SoleOwnedWorkspace};

const ISSUER: &str = "https://auth.example/";

/// One request the mock registry received.
#[derive(Debug)]
pub(super) struct Recorded {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) authorization: Option<String>,
    pub(super) traceparent: Option<String>,
    pub(super) tracestate: Option<String>,
}

#[derive(Clone)]
pub(super) struct MockRegistry {
    /// Status codes to answer with, in order. Requests after the script get `204`.
    script: Arc<Mutex<VecDeque<StatusCode>>>,
    pub(super) requests: Arc<Mutex<Vec<Recorded>>>,
    /// When set, each request waits here until the given number of requests have arrived.
    gate: Option<Arc<Barrier>>,
    /// Requests being answered right now.
    in_flight: Arc<AtomicUsize>,
    /// The most requests that were being answered at one time.
    pub(super) peak: Arc<AtomicUsize>,
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

async fn answer(
    State(registry): State<MockRegistry>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> StatusCode {
    registry.requests.lock().unwrap().push(Recorded {
        method: method.to_string(),
        path: uri.path().to_owned(),
        authorization: header(&headers, AUTHORIZATION.as_str()),
        traceparent: header(&headers, "traceparent"),
        tracestate: header(&headers, "tracestate"),
    });
    let now = registry.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
    registry.peak.fetch_max(now, Ordering::SeqCst);
    if let Some(gate) = &registry.gate {
        gate.wait().await;
    }
    registry.in_flight.fetch_sub(1, Ordering::SeqCst);
    registry
        .script
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or(StatusCode::NO_CONTENT)
}

/// Starts a local stand-in registry. Returns its base URL and its request log.
pub(super) async fn start_registry(script: &[StatusCode]) -> (String, MockRegistry) {
    start_with(script, None).await
}

/// Starts a stand-in that holds each request until `parties` requests are waiting together.
/// A registry that serves one request at a time never gathers them, so such a test never ends.
pub(super) async fn start_gated_registry(parties: usize) -> (String, MockRegistry) {
    start_with(&[], Some(Arc::new(Barrier::new(parties)))).await
}

async fn start_with(script: &[StatusCode], gate: Option<Arc<Barrier>>) -> (String, MockRegistry) {
    let registry = MockRegistry {
        script: Arc::new(Mutex::new(script.iter().copied().collect())),
        requests: Arc::default(),
        gate,
        in_flight: Arc::default(),
        peak: Arc::default(),
    };
    let app = Router::new().fallback(answer).with_state(registry.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base_url, registry)
}

/// Signing settings with a fresh Ed25519 key, pointed at `hosted`. Also returns the public key.
pub(super) fn settings(hosted: &str) -> (RegistryTokenSettings, Vec<u8>) {
    let der = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("ed25519 key");
    let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(der.as_ref()).expect("key pair");
    let pem = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        STANDARD.encode(der.as_ref())
    );
    let settings = RegistryTokenSettings {
        signing_key_pem: pem,
        issuer: ISSUER.into(),
        hosted_registry_url: hosted.into(),
    };
    (settings, pair.public_key().as_ref().to_vec())
}

pub(super) fn hosted(id: &str) -> SoleOwnedWorkspace {
    SoleOwnedWorkspace {
        id: id.into(),
        registry_url: None,
    }
}

/// Checks the bearer token against the public key and returns its claims.
pub(super) fn verified_claims(authorization: &str, public_key: &[u8], audience: &str) -> Value {
    let token = authorization
        .strip_prefix("Bearer ")
        .expect("bearer authorization");
    let decoding = DecodingKey::from_ed_components(&URL_SAFE_NO_PAD.encode(public_key)).unwrap();
    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.set_audience(&[audience]);
    validation.set_issuer(&[ISSUER]);
    decode::<Value>(token, &decoding, &validation)
        .expect("token verifies against the signing key")
        .claims
}
