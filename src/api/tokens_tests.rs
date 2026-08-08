use chrono::{Duration as ChronoDuration, Utc};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};

use super::support_tests::{AUDIENCE, ISSUER, KID, SECRET};

pub(super) fn token(mut claims: Value) -> String {
    let object = claims.as_object_mut().expect("claims object");
    object
        .entry("sub")
        .or_insert_with(|| json!("auth0|integration"));
    object.entry("aud").or_insert_with(|| json!(AUDIENCE));
    object.entry("iss").or_insert_with(|| json!(ISSUER));
    object
        .entry("exp")
        .or_insert_with(|| json!((Utc::now() + ChronoDuration::minutes(5)).timestamp()));
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(KID.to_string());
    encode(&header, &claims, &EncodingKey::from_secret(SECRET)).expect("integration JWT")
}

pub(super) fn token_without_sub() -> String {
    let claims = json!({
        "aud": AUDIENCE,
        "iss": ISSUER,
        "exp": (Utc::now() + ChronoDuration::minutes(5)).timestamp()
    });
    encode(
        &Header {
            alg: Algorithm::HS256,
            kid: Some(KID.to_string()),
            ..Header::default()
        },
        &claims,
        &EncodingKey::from_secret(SECRET),
    )
    .expect("integration JWT")
}

pub(super) fn token_with_secret(claims: Value, secret: &[u8]) -> String {
    encode(
        &Header {
            alg: Algorithm::HS256,
            kid: Some(KID.to_string()),
            ..Header::default()
        },
        &with_defaults(claims),
        &EncodingKey::from_secret(secret),
    )
    .expect("integration JWT")
}

pub(super) fn token_with_algorithm(claims: Value, algorithm: Algorithm) -> String {
    let mut header = Header::new(algorithm);
    header.kid = Some(KID.to_string());
    encode(
        &header,
        &with_defaults(claims),
        &EncodingKey::from_secret(SECRET),
    )
    .expect("integration JWT")
}

fn with_defaults(mut claims: Value) -> Value {
    let object = claims.as_object_mut().expect("claims object");
    object
        .entry("sub")
        .or_insert_with(|| json!("auth0|integration"));
    object.entry("aud").or_insert_with(|| json!(AUDIENCE));
    object.entry("iss").or_insert_with(|| json!(ISSUER));
    object
        .entry("exp")
        .or_insert_with(|| json!((Utc::now() + ChronoDuration::minutes(5)).timestamp()));
    claims
}
