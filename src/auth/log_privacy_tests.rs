use axum::http::{header, HeaderMap};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;

use super::{
    claim_parsing::lenient_claim_string,
    tests::{settings, AUDIENCE, KID},
    verify_bearer, JwksCache,
};
use crate::log_buffer::LogBuffer;

#[test]
fn an_ignored_claim_logs_its_type_and_not_its_value() {
    let (logs, _guard) = LogBuffer::capture();
    lenient_claim_string(json!(["person@example.com"])).unwrap();
    let text = logs.text();
    assert!(text.contains("array"), "{text}");
    assert!(!text.contains("person@example.com"), "{text}");
}

#[tokio::test]
async fn a_claim_of_the_wrong_type_is_not_quoted_in_the_log() {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let claims = json!({"sub": 4_815_162_342_u64, "aud": AUDIENCE, "exp": 4_102_444_800_u64});
    // The secret of the key set in `settings()`.
    let key = EncodingKey::from_secret(b"fideslayer-test-secret-with-enough-entropy")
        .expect("test secret");
    let token = encode(&header, &claims, &key).unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        format!("Bearer {token}").parse().unwrap(),
    );
    let (logs, _guard) = LogBuffer::capture();

    let result = verify_bearer(
        &headers,
        &reqwest::Client::new(),
        &settings(),
        &JwksCache::default(),
    )
    .await;

    assert!(result.is_err());
    let text = logs.text();
    assert!(text.contains("claims JSON"), "{text}");
    assert!(!text.contains("4815162342"), "{text}");
}
