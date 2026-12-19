//! Signing settings, claims and the public JWK for registry tokens.

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde::Serialize;
use serde_json::{json, Value};

use crate::error::ServiceError;

pub(super) const TOKEN_TTL_SECONDS: u64 = 600;
pub(super) const KEY_ID: &str = "registry-token-1";

/// Non-blank environment value. Blank or unset counts as absent.
pub(super) fn env_value(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

/// Signing settings, read from the environment on each call. The key is a secret.
pub(crate) struct RegistryTokenSettings {
    pub(super) signing_key_pem: String,
    pub(super) issuer: String,
    pub(crate) hosted_registry_url: String,
}

impl RegistryTokenSettings {
    // shortcut: read per request, not cached, so no AppState or Settings change is needed.
    // Upgrade: cache the parsed key in AppState once key rotation is needed.
    pub(crate) fn from_env() -> Result<Option<Self>, ServiceError> {
        let Some(signing_key_pem) = env_value("REGISTRY_TOKEN_SIGNING_KEY") else {
            return Ok(None);
        };
        let issuer = env_value("REGISTRY_TOKEN_ISSUER").ok_or_else(|| {
            ServiceError::Configuration(
                "REGISTRY_TOKEN_ISSUER is required with a signing key".into(),
            )
        })?;
        let hosted_registry_url = env_value("HOSTED_REGISTRY_URL").ok_or_else(|| {
            ServiceError::Configuration("HOSTED_REGISTRY_URL is required with a signing key".into())
        })?;
        if !hosted_registry_url.starts_with("https://") {
            return Err(ServiceError::Configuration(
                "HOSTED_REGISTRY_URL must be an https URL".into(),
            ));
        }
        Ok(Some(Self {
            signing_key_pem,
            issuer,
            hosted_registry_url: hosted_registry_url.trim_end_matches('/').to_owned(),
        }))
    }
}

#[derive(Serialize)]
struct RegistryTokenClaims<'a> {
    iss: &'a str,
    sub: &'a str,
    aud: &'a str,
    workspace_id: &'a str,
    iat: u64,
    exp: u64,
}

/// Decodes the PEM body of a PKCS#8 private key to DER.
fn der_from_pem(pem: &str) -> Option<Vec<u8>> {
    let body: String = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect();
    STANDARD.decode(body).ok()
}

/// Returns the public half of an Ed25519 private key as a JWK.
pub(super) fn public_jwk(private_pem: &str) -> Result<Value, ServiceError> {
    let invalid = || {
        ServiceError::Configuration(
            "REGISTRY_TOKEN_SIGNING_KEY must be a PKCS#8 Ed25519 private key".into(),
        )
    };
    let der = der_from_pem(private_pem).ok_or_else(invalid)?;
    // Accepts PKCS#8 v1 (OpenSSL output) and v2; `from_pkcs8` accepts only v2.
    let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(&der).map_err(|_| invalid())?;
    Ok(json!({
        "kty": "OKP",
        "crv": "Ed25519",
        "use": "sig",
        "alg": "EdDSA",
        "kid": KEY_ID,
        "x": URL_SAFE_NO_PAD.encode(pair.public_key().as_ref()),
    }))
}

pub(super) fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// The registry a workspace uses: its own setting, or the hosted default when it has none.
pub(super) fn effective_registry_url(workspace_registry_url: Option<&str>, hosted: &str) -> String {
    workspace_registry_url.unwrap_or(hosted).to_owned()
}

pub(crate) fn sign(
    settings: &RegistryTokenSettings,
    subject: &str,
    workspace_id: &str,
    audience: &str,
) -> Result<String, ServiceError> {
    let iat = now_seconds();
    let claims = RegistryTokenClaims {
        iss: &settings.issuer,
        sub: subject,
        aud: audience,
        workspace_id,
        iat,
        exp: iat + TOKEN_TTL_SECONDS,
    };
    let mut header = Header::new(Algorithm::EdDSA);
    header.kid = Some(KEY_ID.to_owned());
    let key = EncodingKey::from_ed_pem(settings.signing_key_pem.as_bytes()).map_err(|_| {
        ServiceError::Configuration(
            "REGISTRY_TOKEN_SIGNING_KEY must be a PKCS#8 Ed25519 private key".into(),
        )
    })?;
    encode(&header, &claims, &key)
        .map_err(|_| ServiceError::Configuration("registry token signing failed".into()))
}
