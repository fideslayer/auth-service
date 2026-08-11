use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::workspaces::{Workspace, WorkspaceRole};

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct CreateWorkspaceRequest {
    pub(crate) name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpdateWorkspaceRequest {
    pub(crate) name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpsertMembershipRequest {
    pub(crate) user_id: String,
    pub(crate) role: WorkspaceRole,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct DefaultWorkspaceResponse {
    pub(crate) workspace: Workspace,
    pub(crate) created: bool,
}
