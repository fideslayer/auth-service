use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::AuthenticatedPrincipal;

const POLICY_ID: &str = "fideslayer.abac.v1";

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AuthorizationRequest {
    pub action: String,
    pub resource: ResourceAttributes,
    #[serde(default)]
    pub context: RequestContext,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ResourceAttributes {
    pub resource_type: String,
    pub resource_id: String,
    pub workspace_id: String,
    #[serde(default)]
    pub classification: Option<String>,
    #[serde(default)]
    pub environment: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct RequestContext {
    #[serde(default)]
    pub mfa_required: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AuthorizationDecision {
    pub allow: bool,
    pub policy_id: &'static str,
    pub reason_code: &'static str,
}

pub fn evaluate(
    subject: &AuthenticatedPrincipal,
    request: &AuthorizationRequest,
) -> AuthorizationDecision {
    if request.action.trim().is_empty()
        || request.resource.resource_type.trim().is_empty()
        || request.resource.resource_id.trim().is_empty()
        || request.resource.workspace_id.trim().is_empty()
    {
        return deny("invalid_authorization_input");
    }

    if subject.account_status.as_deref().unwrap_or("active") != "active" {
        return deny("subject_inactive");
    }

    if !subject
        .workspace_ids
        .iter()
        .any(|workspace| workspace == &request.resource.workspace_id)
    {
        return deny("workspace_membership_required");
    }

    if request.context.mfa_required && !subject.mfa_verified {
        return deny("mfa_required");
    }

    if request.resource.environment.as_deref() == Some("production")
        && (subject.clearance.as_deref() != Some("restricted") || !subject.mfa_verified)
    {
        return deny("production_change_requires_restricted_mfa");
    }

    if let Some(classification) = request.resource.classification.as_deref() {
        let subject_clearance = subject.clearance.as_deref().unwrap_or("public");
        if clearance_rank(subject_clearance) < clearance_rank(classification) {
            return deny("insufficient_clearance");
        }
    }

    allow()
}

fn allow() -> AuthorizationDecision {
    AuthorizationDecision {
        allow: true,
        policy_id: POLICY_ID,
        reason_code: "policy_allowed",
    }
}

fn deny(reason_code: &'static str) -> AuthorizationDecision {
    AuthorizationDecision {
        allow: false,
        policy_id: POLICY_ID,
        reason_code,
    }
}

fn clearance_rank(value: &str) -> u8 {
    match value {
        "public" => 0,
        "internal" => 1,
        "confidential" => 2,
        "restricted" => 3,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subject() -> AuthenticatedPrincipal {
        AuthenticatedPrincipal {
            user_id: "user_123".to_string(),
            auth0_sub: "auth0|123".to_string(),
            email: Some("user@example.com".to_string()),
            email_verified: true,
            workspace_ids: vec!["workspace_1".to_string()],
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
    fn denies_missing_workspace_membership() {
        let mut request = request();
        request.resource.workspace_id = "workspace_2".to_string();
        let decision = evaluate(&subject(), &request);
        assert!(!decision.allow);
        assert_eq!(decision.reason_code, "workspace_membership_required");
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
}
