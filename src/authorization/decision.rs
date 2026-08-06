use serde::Serialize;
use utoipa::ToSchema;

const POLICY_ID: &str = "fideslayer.abac.v1";

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AuthorizationDecision {
    pub allow: bool,
    pub policy_id: &'static str,
    pub reason_code: &'static str,
}

pub(crate) fn allow() -> AuthorizationDecision {
    AuthorizationDecision {
        allow: true,
        policy_id: POLICY_ID,
        reason_code: "policy_allowed",
    }
}

pub(crate) fn deny(reason_code: &'static str) -> AuthorizationDecision {
    AuthorizationDecision {
        allow: false,
        policy_id: POLICY_ID,
        reason_code,
    }
}
