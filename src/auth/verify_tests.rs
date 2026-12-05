use axum::http::HeaderMap;

use super::bearer_token;
use crate::auth::{
    client_identity::{credential_type, safe_client_id},
    CredentialType,
};

#[test]
fn bearer_token_trims_surrounding_header_whitespace() {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", " \tBearer token\t ".parse().unwrap());

    assert_eq!(bearer_token(&headers).expect("bearer token"), "token");
}

#[test]
fn bearer_token_rejects_whitespace_only_token() {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", "Bearer \t ".parse().unwrap());

    assert!(bearer_token(&headers).is_err());
}

#[test]
fn bearer_token_requires_the_case_sensitive_bearer_scheme() {
    for value in ["Bearer", "bearer token", "Basic token"] {
        let mut headers = HeaderMap::new();
        headers.insert("authorization", value.parse().unwrap());

        assert!(bearer_token(&headers).is_err(), "{value}");
    }
}

#[test]
fn credential_type_splits_web_session_from_machine_and_other_clients() {
    let web = Some("web-app");

    assert_eq!(
        credential_type(None, Some("web-app"), web),
        Some(CredentialType::Session)
    );
    assert_eq!(
        credential_type(Some("client-credentials"), Some("machine"), web),
        Some(CredentialType::ApiToken)
    );
    assert_eq!(
        credential_type(None, Some("other-app"), web),
        Some(CredentialType::ApiToken)
    );
    assert_eq!(credential_type(None, None, web), None);
    assert_eq!(credential_type(None, Some("web-app"), None), None);
}

#[test]
fn safe_client_id_accepts_only_the_registry_character_set() {
    assert_eq!(
        safe_client_id(Some("abc-DEF_1.2:@|")),
        Some("abc-DEF_1.2:@|".to_string())
    );
    assert_eq!(safe_client_id(Some("bad client")), None);
    assert_eq!(safe_client_id(Some("")), None);
    assert_eq!(safe_client_id(None), None);
}
