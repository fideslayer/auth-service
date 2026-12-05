use axum::http::HeaderMap;

use super::bearer_token;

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
