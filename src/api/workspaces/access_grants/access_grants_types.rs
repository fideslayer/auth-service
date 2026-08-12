use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkspacePermission {
    ManageAccess,
    Edit,
    View,
}

impl WorkspacePermission {
    pub(crate) fn relation(self) -> &'static str {
        match self {
            Self::ManageAccess => "manage_access",
            Self::Edit => "edit",
            Self::View => "view",
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpsertWorkspaceAccessGrantRequest {
    pub(crate) permissions: Vec<WorkspacePermission>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub(crate) struct WorkspaceAccessGrant {
    pub(crate) workspace_id: String,
    pub(crate) user_id: String,
    pub(crate) permissions: Vec<WorkspacePermission>,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct WorkspaceAccessGrantsResponse {
    pub(crate) grants: Vec<WorkspaceAccessGrant>,
}
