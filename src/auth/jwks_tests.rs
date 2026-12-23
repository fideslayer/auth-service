use std::time::Duration;

use axum::{http::StatusCode, response::IntoResponse as _};

use super::{decoding_key_for_kid, JwksCache, JwksSource};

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
