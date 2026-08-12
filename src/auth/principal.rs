use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AuthenticatedPrincipal {
    pub user_id: String,
    pub auth0_sub: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub workspace_ids: Vec<String>,
    pub scopes: Vec<String>,
    /// Effective Custom Agent capabilities derived from the requested profile and verified scopes.
    pub effective_capabilities: Vec<String>,
    pub department: Option<String>,
    pub plan: Option<String>,
    pub clearance: Option<String>,
    pub account_status: Option<String>,
    pub mfa_verified: bool,
}
