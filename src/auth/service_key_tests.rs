use std::time::Duration;

use axum::http::{HeaderMap, HeaderValue};

use super::require_service_key;
use crate::config::Settings;

fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: "postgres://localhost/auth-service".to_string(),
        issuer: "https://issuer.example/".to_string(),
        audiences: vec!["audience".to_string()],
        jwks_url: "https://issuer.example/.well-known/jwks.json".to_string(),
        jwks_json: Some("{\"keys\":[]}".to_string()),
        algorithm: "RS256".to_string(),
        service_api_key: "service-test-key".to_string(),
        management_client_id: None,
        management_client_secret: None,
        management_audience: None,
        idp_user_deletion: crate::config::IdpUserDeletion::Auth0,
        web_client_id: None,
        jwks_cache_ttl: Duration::from_secs(300),
        additional_issuers: Vec::new(),
        jwks_request_timeout: Duration::from_secs(5),
        github_oidc: crate::config::GithubOidcSettings::default(),
        invite_email: crate::config::InviteEmailSettings::default(),
        web_cors_allowed_origins: Vec::new(),
    }
}

#[test]
fn service_key_requires_an_exact_utf8_header_value() {
    for (provided, authorized) in [
        (Some("service-test-key"), true),
        (Some("service-test-key-rotated"), false),
        (None, false),
    ] {
        let mut headers = HeaderMap::new();
        if let Some(provided) = provided {
            headers.insert("x-auth-service-key", provided.parse().unwrap());
        }

        assert_eq!(
            require_service_key(&headers, &settings()).is_ok(),
            authorized,
            "{provided:?}"
        );
    }
}

#[test]
fn service_key_rejects_a_non_utf8_header_value() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-auth-service-key",
        HeaderValue::from_bytes(&[0xff]).expect("valid header bytes"),
    );

    assert!(require_service_key(&headers, &settings()).is_err());
}
