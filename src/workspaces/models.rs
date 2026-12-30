use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    Owner,
    Member,
}

impl WorkspaceRole {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Member => "member",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub created_by: String,
    #[serde(default, with = "crate::clock::option_rfc3339")]
    #[schema(value_type = Option<String>, format = DateTime)]
    pub archived_at: Option<Timestamp>,
    #[serde(with = "crate::clock::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
    #[serde(with = "crate::clock::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: Timestamp,
    /// Registry this workspace uses. `None` means the hosted default registry.
    #[serde(default)]
    pub registry_url: Option<String>,
}

/// A workspace that only one user owns, with the registry it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoleOwnedWorkspace {
    pub id: String,
    /// `None` means the hosted default registry.
    pub registry_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WorkspaceMembership {
    pub workspace_id: String,
    pub user_id: String,
    pub role: WorkspaceRole,
}

/// A pending invitation. `email` is already normalized; `created_at` is set by storage.
#[derive(Debug, Clone)]
pub struct WorkspaceInvitation {
    pub workspace_id: String,
    pub email: String,
    pub role: WorkspaceRole,
    pub invited_by: String,
    /// When the invitation stops being claimable.
    pub expires_at: Timestamp,
}

#[derive(Debug, Clone)]
pub struct CreateWorkspaceInput {
    pub name: String,
    pub created_by: String,
}

#[derive(Debug, Clone)]
pub struct UpdateWorkspaceInput {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ProvisionedWorkspace {
    pub workspace: Workspace,
    pub created: bool,
}
