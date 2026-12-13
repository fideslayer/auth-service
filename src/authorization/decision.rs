use serde::Serialize;
use utoipa::ToSchema;

use crate::auth::CredentialType;

const POLICY_ID: &str = "fideslayer.abac.v1";

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AuthorizationDecision {
    pub allow: bool,
    pub policy_id: &'static str,
    pub reason_code: &'static str,
    /// The verified token's Auth0 `azp` client id, when it has safe characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[allow(clippy::doc_markdown)] // keeps the OpenAPI description text unchanged
    /// Session for the web app client; api_token for client-credentials tokens. Absent when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_type: Option<CredentialType>,
    /// The verified principal's internal user id, the same value /v1/verify returns as `user_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

pub(crate) fn allow() -> AuthorizationDecision {
    AuthorizationDecision {
        allow: true,
        policy_id: POLICY_ID,
        reason_code: "policy_allowed",
        client_id: None,
        credential_type: None,
        user_id: None,
    }
}

pub(crate) fn deny(reason_code: &'static str) -> AuthorizationDecision {
    AuthorizationDecision {
        allow: false,
        policy_id: POLICY_ID,
        reason_code,
        client_id: None,
        credential_type: None,
        user_id: None,
    }
}
