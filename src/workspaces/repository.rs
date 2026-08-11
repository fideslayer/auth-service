use std::sync::Arc;

use async_trait::async_trait;

use crate::error::ServiceError;

use super::{CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace};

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
}

pub type DynWorkspaceRepository = Arc<dyn WorkspaceRepository>;
