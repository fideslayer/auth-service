use std::time::Duration;

use super::*;

pub(super) fn settings() -> Settings {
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
        additional_issuers: Vec::new(),
        jwks_request_timeout: Duration::from_secs(5),
        github_oidc: crate::config::GithubOidcSettings::default(),
        invite_email: crate::config::InviteEmailSettings::default(),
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
        Err(ServiceError::Configuration(message)) if message == "AUTH0_JWT_ALGORITHM must be RS256 or ES256"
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
fn startup_rejects_blank_inline_jwks_without_a_jwks_url() {
    for jwks_url in ["", " \n\t "] {
        let mut settings = settings();
        settings.algorithm = "RS256".to_string();
        settings.jwks_json = Some(" \n\t ".to_string());
        settings.jwks_url = jwks_url.to_string();

        assert!(matches!(
            settings.validate_for_startup(),
            Err(ServiceError::Configuration(message)) if message == "AUTH0_JWKS_URL is required"
        ));
    }
}

#[test]
fn additional_issuers_accepts_trimmed_https_entries_and_skips_blanks() {
    let issuers = additional_issuers_from_setting(
        " https://auth.fideslayer.com/ , ,https://auth.staging.fideslayer.com/ ",
    )
    .unwrap();

    assert_eq!(
        issuers,
        [
            "https://auth.fideslayer.com/",
            "https://auth.staging.fideslayer.com/"
        ]
    );
}

#[test]
fn additional_issuers_rejects_malformed_entries() {
    for value in [
        "auth.fideslayer.com/",
        "ftp://auth.fideslayer.com/",
        "not a url",
    ] {
        assert!(
            matches!(
                additional_issuers_from_setting(value),
                Err(ServiceError::Configuration(message))
                    if message.contains("AUTH0_ADDITIONAL_ISSUERS")
            ),
            "value: {value}"
        );
    }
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
