use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    invitation_email::EmailDelivery,
    workspaces::{Workspace, WorkspaceMembership, WorkspaceRole},
};

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct CreateWorkspaceRequest {
    pub(crate) name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpdateWorkspaceRequest {
    pub(crate) name: String,
}

/// `registry_url` of `null` or an empty string clears it and restores the hosted default.
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct SetRegistryUrlRequest {
    pub(crate) registry_url: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpdateMembershipRequest {
    pub(crate) role: WorkspaceRole,
}

/// Send exactly one of `user_id` (adds the member now) or `email` (stores a pending invitation).
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct CreateMembershipRequest {
    pub(crate) user_id: Option<String>,
    pub(crate) email: Option<String>,
    pub(crate) role: WorkspaceRole,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct InvitationResponse {
    pub(crate) workspace_id: String,
    pub(crate) email: String,
    pub(crate) role: WorkspaceRole,
    pub(crate) status: String,
    /// When the invitation expires (7 days after it was made).
    #[serde(with = "crate::clock::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub(crate) expires_at: jiff::Timestamp,
    pub(crate) email_delivery: EmailDelivery,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(untagged)]
pub(crate) enum CreateMembershipResponse {
    Membership(WorkspaceMembership),
    Invitation(InvitationResponse),
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct DefaultWorkspaceResponse {
    pub(crate) workspace: Workspace,
    pub(crate) created: bool,
}
