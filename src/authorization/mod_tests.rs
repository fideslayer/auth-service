use super::*;
use crate::auth::AuthenticatedPrincipal;

fn subject() -> AuthenticatedPrincipal {
    AuthenticatedPrincipal {
        user_id: "user_123".to_string(),
        auth0_sub: "auth0|123".to_string(),
        email: Some("user@example.com".to_string()),
        email_verified: true,
        workspace_ids: vec!["workspace_1".to_string()],
        scopes: vec!["fideslayer:read".to_string()],
        requested_capabilities: Vec::new(),
        effective_capabilities: Vec::new(),
        can_request_write: false,
        department: Some("security".to_string()),
        plan: Some("enterprise".to_string()),
        clearance: Some("internal".to_string()),
        account_status: Some("active".to_string()),
        mfa_verified: true,
    }
}

fn request() -> AuthorizationRequest {
    AuthorizationRequest {
        action: "run".to_string(),
        resource: ResourceAttributes {
            resource_type: "flow".to_string(),
            resource_id: "flow_1".to_string(),
            workspace_id: "workspace_1".to_string(),
            classification: Some("internal".to_string()),
            environment: Some("staging".to_string()),
        },
        context: RequestContext::default(),
    }
}

#[test]
fn allows_matching_subject_and_resource_attributes() {
    let decision = evaluate(&subject(), &request());
    assert!(decision.allow);
    assert_eq!(decision.reason_code, "policy_allowed");
}

#[test]
fn token_workspace_claim_does_not_decide_authorization() {
    let mut request = request();
    request.resource.workspace_id = "workspace_2".to_string();
    let decision = evaluate(&subject(), &request);
    assert!(decision.allow);
    assert_eq!(decision.reason_code, "policy_allowed");
}

#[test]
fn allows_workspace_prompt_library_writes_without_environment_local_policy() {
    let mut request = request();
    request.action = "write".to_string();
    request.resource.resource_type = "environment_prompt_library".to_string();
    request.resource.resource_id = "workspace_1".to_string();
    request.resource.classification = Some("restricted".to_string());
    request.resource.environment = Some("production".to_string());
    let mut subject = subject();
    subject.clearance = Some("public".to_string());
    subject.mfa_verified = false;

    let decision = evaluate(&subject, &request);

    assert!(decision.allow);
    assert_eq!(decision.reason_code, "policy_allowed");
}

#[test]
fn denies_workspace_prompt_library_with_a_non_workspace_resource_id() {
    let mut request = request();
    request.action = "read".to_string();
    request.resource.resource_type = "environment_prompt_library".to_string();
    request.resource.resource_id = "production".to_string();

    let decision = evaluate(&subject(), &request);

    assert!(!decision.allow);
    assert_eq!(decision.reason_code, "invalid_authorization_input");
}

#[test]
fn denies_insufficient_clearance() {
    let mut request = request();
    request.resource.classification = Some("restricted".to_string());
    let decision = evaluate(&subject(), &request);
    assert!(!decision.allow);
    assert_eq!(decision.reason_code, "insufficient_clearance");
}

#[test]
fn denies_when_mfa_is_required() {
    let mut subject = subject();
    subject.mfa_verified = false;
    let mut request = request();
    request.context.mfa_required = true;
    let decision = evaluate(&subject, &request);
    assert!(!decision.allow);
    assert_eq!(decision.reason_code, "mfa_required");
}

#[test]
fn rejects_actions_outside_the_openfga_relation_allowlist() {
    let mut request = request();
    request.action = "arbitrary_relation".to_string();

    let decision = evaluate(&subject(), &request);

    assert!(!decision.allow);
    assert_eq!(decision.reason_code, "unsupported_relationship_action");
}

#[test]
fn denies_production_without_restricted_clearance_and_mfa() {
    let mut request = request();
    request.resource.environment = Some("production".to_string());
    let decision = evaluate(&subject(), &request);
    assert!(!decision.allow);
    assert_eq!(
        decision.reason_code,
        "production_change_requires_restricted_mfa"
    );
}
