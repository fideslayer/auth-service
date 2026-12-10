use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::AccountStatus;

/// The closed hierarchy of data clearances recognized by Auth Service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Clearance {
    /// Information intended for public access.
    Public,
    /// Information intended for organization members.
    Internal,
    /// Sensitive information requiring elevated access.
    Confidential,
    /// The most sensitive information requiring restricted access.
    Restricted,
}

impl Clearance {
    pub(crate) const fn rank(self) -> u8 {
        match self {
            Self::Public => 0,
            Self::Internal => 1,
            Self::Confidential => 2,
            Self::Restricted => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AuthenticatedPrincipal {
    pub user_id: String,
    pub auth0_sub: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub workspace_ids: Vec<String>,
    /// Workspace roles from the verified token claim, keyed by workspace id.
    pub workspace_roles: BTreeMap<String, String>,
    pub scopes: Vec<String>,
    /// Capabilities explicitly requested for the user's Custom Agent.
    pub requested_capabilities: Vec<String>,
    /// Effective Custom Agent capabilities derived from the requested profile and verified scopes.
    pub effective_capabilities: Vec<String>,
    /// Whether the verified bearer token can request the bounded write capability.
    pub can_request_write: bool,
    pub department: Option<String>,
    pub plan: Option<String>,
    pub clearance: Option<Clearance>,
    pub account_status: AccountStatus,
    pub mfa_verified: bool,
    /// The signed-in person's name from the Auth0 access token, when Auth0 sends one.
    pub name: Option<String>,
    /// The OAuth client's name from the Auth0 access token, when Auth0 sends one.
    pub client_name: Option<String>,
}
