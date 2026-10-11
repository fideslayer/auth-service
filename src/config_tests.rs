use std::time::Duration;

use super::*;

fn settings() -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: "postgres://localhost/auth-service".to_string(),
        issuer: "https://issuer.example/".to_string(),
        audiences: vec!["audience".to_string()],
        jwks_url: "https://issuer.example/.well-known/jwks.json".to_string(),
        jwks_json: Some("{\"keys\":[]}".to_string()),
        algorithm: "HS256".to_string(),
        service_api_key: "service-key".to_string(),
        management_client_id: None,
        management_client_secret: None,
        management_audience: None,
        web_client_id: None,
        jwks_cache_ttl: Duration::from_secs(300),
        jwks_request_timeout: Duration::from_secs(5),
        github_oidc: crate::config::GithubOidcSettings::default(),
    }
}

#[test]
fn startup_rejects_non_rs256_even_with_inline_jwks() {
    assert!(matches!(
        settings().validate_for_startup(),
        Err(ServiceError::Configuration(message)) if message.contains("RS256")
    ));
}

#[test]
fn startup_rejects_a_blank_jwt_algorithm() {
    let mut settings = settings();
    settings.algorithm = " \t\n".to_string();

    assert!(matches!(
        settings.validate_for_startup(),
        Err(ServiceError::Configuration(message)) if message == "AUTH0_JWT_ALGORITHM must be RS256"
    ));
}

#[test]
fn startup_rejects_an_empty_audience_list() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    assert!(settings.validate_for_startup().is_ok());
    settings.audiences.clear();

    assert!(matches!(
        settings.validate_for_startup(),
        Err(ServiceError::Configuration(message))
            if message == "AUTH0_AUDIENCES must contain at least one audience"
    ));
}

#[test]
fn startup_rejects_a_blank_database_url() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.database_url = " \t\n".to_string();

    assert!(matches!(
        settings.validate_for_startup(),
        Err(ServiceError::Configuration(message))
            if message == "AUTH_SERVICE_DATABASE_URL is required"
    ));
}

#[test]
fn startup_rejects_a_blank_issuer() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.issuer = " \t\n".to_string();

    assert!(matches!(
        settings.validate_for_startup(),
        Err(ServiceError::Configuration(message)) if message == "AUTH0_ISSUER is required"
    ));
}

#[test]
fn startup_rejects_an_empty_or_blank_service_api_key() {
    for service_api_key in ["", " \t\n"] {
        let mut settings = settings();
        settings.algorithm = "RS256".to_string();
        settings.service_api_key = service_api_key.to_string();

        assert!(matches!(
            settings.validate_for_startup(),
            Err(ServiceError::Configuration(message)) if message.contains("AUTH_SERVICE_API_KEY")
        ));
    }
}

#[test]
fn startup_rejects_empty_inline_jwks_without_a_jwks_url() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.jwks_json = Some(" \n\t ".to_string());
    settings.jwks_url.clear();

    assert!(matches!(
        settings.validate_for_startup(),
        Err(ServiceError::Configuration(message)) if message.contains("AUTH0_JWKS_URL")
    ));
}

#[test]
fn startup_rejects_a_blank_remote_jwks_url() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.jwks_json = None;
    settings.jwks_url = " \n\t ".to_string();

    assert!(matches!(
        settings.validate_for_startup(),
        Err(ServiceError::Configuration(message)) if message == "AUTH0_JWKS_URL is required"
    ));
}

#[test]
fn startup_accepts_valid_inline_jwks_without_a_jwks_url() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.jwks_url.clear();

    assert!(settings.validate_for_startup().is_ok());
}

#[test]
fn startup_accepts_remote_jwks_without_an_inline_override() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.jwks_json = None;

    assert!(settings.validate_for_startup().is_ok());
}

#[test]
fn algorithm_rejects_an_unsupported_value() {
    let mut settings = settings();
    settings.algorithm = "ES256".to_string();

    assert!(matches!(
        settings.algorithm(),
        Err(ServiceError::Configuration(message))
            if message == "unsupported AUTH0_JWT_ALGORITHM ES256"
    ));
}
