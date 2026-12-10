use super::tests::settings;
use super::*;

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
