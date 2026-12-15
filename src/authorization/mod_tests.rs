use super::resource::Classification;
use super::*;
use crate::auth::{AccountStatus, AuthenticatedPrincipal, Clearance};

fn subject() -> AuthenticatedPrincipal {
    AuthenticatedPrincipal {
        user_id: "user_123".to_string(),
        auth0_sub: "auth0|123".to_string(),
        email: Some("user@example.com".to_string()),
        email_verified: true,
        workspace_ids: vec!["workspace_1".to_string()],
        workspace_roles: Default::default(),
        scopes: vec!["fideslayer:read".to_string()],
        requested_capabilities: Vec::new(),
        effective_capabilities: Vec::new(),
        can_request_write: false,
        department: Some("security".to_string()),
        plan: Some("enterprise".to_string()),
        clearance: Some(Clearance::Internal),
        account_status: AccountStatus::Active,
        mfa_verified: true,
        name: None,
        client_name: None,
        client_id: None,
        credential_type: None,
    }
}

fn request() -> AuthorizationRequest {
    AuthorizationRequest {
        action: WorkspaceAction::Run,
        resource: ResourceAttributes {
            resource_type: "flow".to_string(),
            resource_id: "flow_1".to_string(),
            workspace_id: "workspace_1".to_string(),
            classification: Some(Classification::Internal),
            environment: Some(Environment::Staging),
            system_id: None,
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
fn denies_insufficient_clearance() {
    let mut request = request();
    request.resource.classification = Some(Classification::Restricted);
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
fn denies_production_without_restricted_clearance_and_mfa() {
    let mut request = request();
    request.resource.environment = Some(Environment::Production);
    let decision = evaluate(&subject(), &request);
    assert!(!decision.allow);
    assert_eq!(
        decision.reason_code,
        "production_change_requires_restricted_mfa"
    );
}

#[test]
fn clearance_rank_enforces_each_boundary() {
    let cases = [
        (Clearance::Public, Classification::Public, true),
        (Clearance::Public, Classification::Internal, false),
        (Clearance::Internal, Classification::Internal, true),
        (Clearance::Internal, Classification::Confidential, false),
        (Clearance::Confidential, Classification::Confidential, true),
        (Clearance::Confidential, Classification::Restricted, false),
        (Clearance::Restricted, Classification::Restricted, true),
    ];

    for (subject_clearance, classification, allowed) in cases {
        let mut subject = subject();
        subject.clearance = Some(subject_clearance);
        let mut request = request();
        request.resource.classification = Some(classification);

        let decision = evaluate(&subject, &request);
        assert_eq!(
            decision.allow, allowed,
            "{subject_clearance:?} -> {classification:?}"
        );
    }
}

#[test]
fn preview_is_treated_as_non_production() {
    let mut subject = subject();
    subject.clearance = Some(Clearance::Internal);
    subject.mfa_verified = false;
    let mut request = request();
    request.resource.environment = Some(Environment::Preview);

    let decision = evaluate(&subject, &request);
    assert!(decision.allow);
    assert_eq!(decision.reason_code, "policy_allowed");
}

#[test]
fn production_still_needs_restricted_clearance_and_mfa_but_preview_does_not() {
    let mut restricted_without_mfa = subject();
    restricted_without_mfa.clearance = Some(Clearance::Restricted);
    restricted_without_mfa.mfa_verified = false;
    let mut production = request();
    production.resource.environment = Some(Environment::Production);
    let mut preview = request();
    preview.resource.environment = Some(Environment::Preview);

    assert!(!evaluate(&restricted_without_mfa, &production).allow);
    assert!(evaluate(&restricted_without_mfa, &preview).allow);
}
