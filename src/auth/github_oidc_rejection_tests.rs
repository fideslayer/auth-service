use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;

use super::github_oidc_tests::{assert_rejected, claims, sign, sign_with, verify, KID};
use crate::error::ServiceError;

/// Header `{"alg":"none","typ":"JWT"}` with an empty payload and signature.
const NONE_ALG_TOKEN: &str = "eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.e30.";

#[tokio::test]
async fn hs256_token_is_rejected() {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    let key = EncodingKey::from_secret(b"shared-secret").expect("test secret");
    let token = encode(&header, &claims(), &key).expect("hs256 jwt");
    assert!(matches!(
        verify(&token).await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn none_algorithm_token_is_rejected() {
    assert!(matches!(
        verify(NONE_ALG_TOKEN).await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn token_missing_kid_is_rejected() {
    let token = sign_with(&Header::new(Algorithm::RS256), &claims());
    assert!(matches!(
        verify(&token).await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn token_with_unknown_kid_is_rejected() {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some("unknown-key".to_string());
    let token = sign_with(&header, &claims());
    assert!(matches!(
        verify(&token).await,
        Err(ServiceError::TokenRejected("unknown key id"))
    ));
}

#[tokio::test]
async fn token_with_bad_signature_is_rejected() {
    let mut token = sign(&claims());
    // The first signature character carries six full bits, so changing it always alters the signature.
    let start = token.rfind('.').expect("signature segment") + 1;
    let replacement = if token[start..].starts_with('A') {
        "B"
    } else {
        "A"
    };
    token.replace_range(start..start + 1, replacement);
    assert!(matches!(
        verify(&token).await,
        Err(ServiceError::Unauthorized)
    ));
}

#[tokio::test]
async fn token_with_future_nbf_is_rejected() {
    assert_rejected(|c| c["nbf"] = json!(jiff::Timestamp::now().as_second() + 600)).await;
}
