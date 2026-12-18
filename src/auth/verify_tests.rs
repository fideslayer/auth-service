use axum::http::HeaderMap;

use super::bearer_token;
use super::JwtClaims;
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
        credential_type(None, false, Some("web-app"), web),
        Some(CredentialType::Session)
    );
    assert_eq!(
        credential_type(Some("client-credentials"), false, Some("machine"), web),
        Some(CredentialType::ApiToken)
    );
    assert_eq!(credential_type(None, false, Some("other-app"), web), None);
    assert_eq!(credential_type(None, false, None, web), None);
    assert_eq!(credential_type(None, false, Some("web-app"), None), None);
}

#[test]
fn jwt_claims_ignore_a_non_string_azp_or_gty() {
    let claims: JwtClaims =
        serde_json::from_str(r#"{"sub":"user-1","azp":["not-a-string"],"gty":42}"#)
            .expect("claims with non-string azp/gty still decode");
    assert_eq!(claims.azp, None);
    assert_eq!(claims.gty, None);

    let claims: JwtClaims =
        serde_json::from_str(r#"{"sub":"user-1","azp":"client-1","gty":"client-credentials"}"#)
            .expect("string claims decode");
    assert_eq!(claims.azp.as_deref(), Some("client-1"));
    assert_eq!(claims.gty.as_deref(), Some("client-credentials"));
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
