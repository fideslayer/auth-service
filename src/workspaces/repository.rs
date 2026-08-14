use std::sync::Arc;

use async_trait::async_trait;

use crate::error::ServiceError;

use super::{
    CreateWorkspaceInput, CreateWorkspaceInvitationInput, ProvisionedWorkspace,
    UpdateWorkspaceInput, Workspace, WorkspaceInvitation,
};

#[async_trait]
pub trait WorkspaceRepository: Send + Sync {
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError>;
    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError>;
    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError>;
    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError>;
    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError>;
    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError>;
    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError>;
    async fn create_invitation(
        &self,
        input: CreateWorkspaceInvitationInput,
    ) -> Result<WorkspaceInvitation, ServiceError>;
    async fn list_invitations(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<WorkspaceInvitation>, ServiceError>;
    async fn revoke_invitation(
        &self,
        workspace_id: &str,
        invitation_id: &str,
    ) -> Result<Option<WorkspaceInvitation>, ServiceError>;
    async fn claim_invitation(
        &self,
        invitation_id: &str,
        email: &str,
        accepted_by: &str,
    ) -> Result<Option<WorkspaceInvitation>, ServiceError>;
    async fn release_invitation_claim(
        &self,
        invitation_id: &str,
        email: &str,
        accepted_by: &str,
    ) -> Result<Option<WorkspaceInvitation>, ServiceError>;
    async fn complete_invitation_claim(
        &self,
        invitation_id: &str,
        email: &str,
        accepted_by: &str,
    ) -> Result<Option<WorkspaceInvitation>, ServiceError>;
}

pub type DynWorkspaceRepository = Arc<dyn WorkspaceRepository>;
