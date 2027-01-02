use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{http::StatusCode, response::IntoResponse as _, routing::get, Router};

use super::{decoding_key_for_kid, load_jwks, JwksCache, JwksSource};

#[tokio::test]
async fn a_bad_key_in_our_key_set_is_a_server_error() {
    let source = JwksSource {
        issuer: "https://issuer.example/",
        url: "",
        upstream: crate::outbound::upstream::AUTH0_JWKS,
        url_setting: "AUTH0_JWKS_URL",
        json: Some(r#"{"keys":[{"kty":"RSA","kid":"bad","n":"!!!","e":"AQAB"}]}"#),
        cache_ttl: Duration::from_secs(1),
        request_timeout: Duration::from_secs(1),
    };

    let result = decoding_key_for_kid(
        &reqwest::Client::new(),
        &source,
        &JwksCache::default(),
        "bad",
    )
    .await;

    let Err(error) = result else {
        panic!("a bad key must give no decoding key");
    };
    assert_eq!(
        error.into_response().status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

/// Collects formatted log lines so a test can read them.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn a_poisoned_cache_lock_is_logged_and_the_keys_are_still_fetched() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/jwks", listener.local_addr().unwrap());
    let app = Router::new().route("/jwks", get(|| async { r#"{"keys":[]}"# }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let source = JwksSource {
        issuer: "https://issuer.example/",
        url: &url,
        url_setting: "AUTH0_JWKS_URL",
        json: None,
        cache_ttl: Duration::from_secs(60),
        request_timeout: Duration::from_secs(5),
    };
    let cache = JwksCache::default();
    let poisoner = cache.clone();
    let panicked = std::thread::spawn(move || {
        let _guard = poisoner.value.write().unwrap();
        panic!("poison the cache lock");
    })
    .join();
    assert!(panicked.is_err());

    let captured = Captured::default();
    let writer = captured.clone();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_ansi(false)
            .finish(),
    );
    tracing::callsite::rebuild_interest_cache();
    let result = load_jwks(&reqwest::Client::new(), &source, &cache, false).await;

    assert!(result.is_ok_and(|jwks| jwks.keys.is_empty()));
    let log = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    for message in ["JWKS cache not read", "JWKS cache not updated"] {
        let line = log.lines().find(|line| line.contains(message));
        let line = line.unwrap_or_else(|| panic!("no `{message}` line in: {log}"));
        assert!(line.contains("WARN"), "{line}");
        assert!(line.contains("https://issuer.example/"), "{line}");
    }
}
