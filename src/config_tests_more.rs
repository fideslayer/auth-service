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
    settings.algorithm = "PS256".to_string();

    assert!(matches!(
        settings.algorithm(),
        Err(ServiceError::Configuration(message))
            if message == "unsupported AUTH0_JWT_ALGORITHM PS256"
    ));
}

#[test]
fn additional_issuers_accepts_http_and_no_trailing_slash() {
    let issuers = additional_issuers_from_setting(
        "http://keycloak:8080/realms/fideslayer,https://idp.example/realms/a",
    )
    .unwrap();

    assert_eq!(issuers.len(), 2);
}

#[test]
fn accepted_issuers_cover_both_slash_forms_of_every_issuer() {
    let mut settings = settings();
    settings.issuer = "http://keycloak:8080/realms/fideslayer".to_string();
    settings.additional_issuers = vec!["https://idp.example/".to_string()];

    assert_eq!(
        settings.accepted_issuers(),
        [
            "http://keycloak:8080/realms/fideslayer",
            "http://keycloak:8080/realms/fideslayer/",
            "https://idp.example",
            "https://idp.example/",
        ]
    );
}

#[test]
fn startup_accepts_es256() {
    let mut settings = settings();
    settings.algorithm = "ES256".to_string();

    assert!(settings.validate_for_startup().is_ok());
}

#[test]
fn startup_skips_github_jwks_when_github_oidc_is_disabled() {
    let mut settings = settings();
    settings.algorithm = "RS256".to_string();
    settings.github_oidc.jwks_url.clear();
    settings.github_oidc.jwks_json = None;
    assert!(settings.validate_for_startup().is_err());

    settings.github_oidc.enabled = false;
    assert!(settings.validate_for_startup().is_ok());
}
