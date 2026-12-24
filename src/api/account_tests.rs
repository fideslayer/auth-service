use super::{auth0_token_url, percent_encode};

#[test]
fn builds_token_url_when_issuer_ends_with_slash() {
    assert_eq!(
        auth0_token_url("https://tenant.example.auth0.com/"),
        "https://tenant.example.auth0.com/oauth/token"
    );
}

#[test]
fn builds_token_url_when_issuer_has_no_trailing_slash() {
    assert_eq!(
        auth0_token_url("https://tenant.example.auth0.com"),
        "https://tenant.example.auth0.com/oauth/token"
    );
}

#[test]
fn encodes_auth0_subject_path_segments() {
    assert_eq!(
        percent_encode("google-oauth2|abc/def"),
        "google-oauth2%7Cabc%2Fdef"
    );
}

#[test]
fn preserves_rfc3986_unreserved_bytes_and_encodes_utf8() {
    assert_eq!(percent_encode("AZaz09-._~"), "AZaz09-._~");
    assert_eq!(percent_encode("auth0|café"), "auth0%7Ccaf%C3%A9");
}
