use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Account lifecycle state carried by a verified JWT.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    /// Account is active and may be authorized.
    #[default]
    Active,
    /// Account is suspended and must not be authorized.
    Suspended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AuthenticatedPrincipal {
    pub user_id: String,
    pub auth0_sub: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub workspace_ids: Vec<String>,
    pub scopes: Vec<String>,
    /// Capabilities explicitly requested for the user's Custom Agent.
    pub requested_capabilities: Vec<String>,
    /// Effective Custom Agent capabilities derived from the requested profile and verified scopes.
    pub effective_capabilities: Vec<String>,
    /// Whether the verified bearer token can request the bounded write capability.
    pub can_request_write: bool,
    pub department: Option<String>,
    pub plan: Option<String>,
    pub clearance: Option<String>,
    pub account_status: AccountStatus,
    pub mfa_verified: bool,
}
