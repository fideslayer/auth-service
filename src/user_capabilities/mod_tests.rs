use super::{CustomAgentCapability, UserCapabilityProfile};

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
