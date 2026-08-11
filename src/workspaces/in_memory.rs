mod defaults;

use std::{collections::HashMap, sync::RwLock};

use async_trait::async_trait;
use chrono::Utc;

use crate::error::ServiceError;

use super::{
    postgres::generated_workspace_id, CreateWorkspaceInput, ProvisionedWorkspace,
    UpdateWorkspaceInput, Workspace, WorkspaceRepository,
};

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    state: RwLock<InMemoryWorkspaceState>,
}

#[derive(Default)]
pub(super) struct InMemoryWorkspaceState {
    workspaces: HashMap<String, Workspace>,
    defaults: HashMap<String, String>,
}

impl InMemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn seed_workspace(&self, workspace: Workspace) {
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .insert(workspace.id.clone(), workspace);
    }
}

#[async_trait]
impl WorkspaceRepository for InMemoryWorkspaceRepository {
    async fn get_workspace(&self, workspace_id: &str) -> Result<Option<Workspace>, ServiceError> {
        Ok(self
            .state
            .read()
            .expect("workspace state read lock")
            .workspaces
            .get(workspace_id)
            .cloned())
    }

    async fn get_workspaces(
        &self,
        workspace_ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError> {
        let state = self.state.read().expect("workspace state read lock");
        Ok(workspace_ids
            .iter()
            .filter_map(|id| state.workspaces.get(id).cloned())
            .collect())
    }

    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        let now = Utc::now();
        let workspace = Workspace {
            id: generated_workspace_id(),
            name: input.name,
            created_by: input.created_by,
            archived_at: None,
            created_at: now,
            updated_at: now,
        };
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .insert(workspace.id.clone(), workspace.clone());
        Ok(workspace)
    }

    async fn delete_workspace(&self, workspace_id: &str) -> Result<(), ServiceError> {
        self.state
            .write()
            .expect("workspace state write lock")
            .workspaces
            .remove(workspace_id);
        Ok(())
    }

    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        defaults::provision_default_workspace(&self.state, input)
    }

    async fn update_workspace(
        &self,
        workspace_id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().expect("workspace state write lock");
        let Some(workspace) = state.workspaces.get_mut(workspace_id) else {
            return Ok(None);
        };
        if workspace.archived_at.is_some() {
            return Ok(None);
        }
        workspace.name = input.name;
        workspace.updated_at = Utc::now();
        Ok(Some(workspace.clone()))
    }

    async fn archive_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().expect("workspace state write lock");
        let Some(workspace) = state.workspaces.get_mut(workspace_id) else {
            return Ok(None);
        };
        if workspace.archived_at.is_none() {
            workspace.archived_at = Some(Utc::now());
            workspace.updated_at = Utc::now();
        }
        Ok(Some(workspace.clone()))
    }
}
