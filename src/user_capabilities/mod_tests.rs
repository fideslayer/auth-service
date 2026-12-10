use super::{CustomAgentCapability, UserCapabilityProfile};
use crate::error::ServiceError;

#[test]
fn effective_capabilities_are_limited_to_requested_capabilities_with_verified_scopes() {
    let profile = UserCapabilityProfile {
        requested_capabilities: vec![CustomAgentCapability::Read, CustomAgentCapability::Write],
        updated_at: None,
    };

    assert_eq!(
        profile.effective_for_scopes(&["fideslayer:read".to_string()]),
        vec!["read"]
    );
}

#[test]
fn effective_capabilities_include_write_only_with_verified_write_scope() {
    let profile = UserCapabilityProfile {
        requested_capabilities: vec![CustomAgentCapability::Read, CustomAgentCapability::Write],
        updated_at: None,
    };

    assert_eq!(
        profile.effective_for_scopes(&["fideslayer:write".to_string()]),
        vec!["write"]
    );
}

#[test]
fn validate_rejects_duplicate_requested_capabilities() {
    let profile = UserCapabilityProfile {
        requested_capabilities: vec![CustomAgentCapability::Read, CustomAgentCapability::Read],
        updated_at: None,
    };

    assert!(matches!(
        profile.validate(),
        Err(ServiceError::BadRequest(message)) if message == "requested_capabilities must not contain duplicates"
    ));
}

#[test]
fn validate_accepts_unique_requested_capabilities() {
    let profile = UserCapabilityProfile {
        requested_capabilities: vec![CustomAgentCapability::Read, CustomAgentCapability::Write],
        updated_at: None,
    };

    assert!(profile.validate().is_ok());
}

#[test]
fn validate_rejects_non_adjacent_duplicate_requested_capabilities() {
    let profile = UserCapabilityProfile {
        requested_capabilities: vec![
            CustomAgentCapability::Read,
            CustomAgentCapability::Write,
            CustomAgentCapability::Read,
        ],
        updated_at: None,
    };

    assert!(matches!(
        profile.validate(),
        Err(ServiceError::BadRequest(message)) if message == "requested_capabilities must not contain duplicates"
    ));
}
