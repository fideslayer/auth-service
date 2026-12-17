use super::{parse, IdpUserDeletion};
use crate::error::ServiceError;

#[test]
fn accepts_auth0_and_none() {
    assert_eq!(parse("auth0").unwrap(), IdpUserDeletion::Auth0);
    assert_eq!(parse("none").unwrap(), IdpUserDeletion::None);
}

#[test]
fn rejects_any_other_value_including_case_variants() {
    for value in ["keycloak", "NONE", "Auth0", "true"] {
        assert!(
            matches!(parse(value), Err(ServiceError::Configuration(message)) if message.contains("IDP_USER_DELETION")),
            "{value} must be rejected"
        );
    }
}
