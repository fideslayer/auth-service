use jiff::Timestamp;

use super::InMemoryWorkspaceRepository;
use crate::error::ServiceError;
use crate::workspaces::postgres::generated_workspace_id;
use crate::workspaces::{
    CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
    WorkspaceMembership, WorkspaceRole,
};

impl InMemoryWorkspaceRepository {
    pub(super) async fn get_workspace_inner(
        &self,
        id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        Ok(self.state.read().unwrap().workspaces.get(id).cloned())
    }
    pub(super) async fn get_workspaces_inner(
        &self,
        ids: &[String],
    ) -> Result<Vec<Workspace>, ServiceError> {
        let state = self.state.read().unwrap();
        Ok(ids
            .iter()
            .filter_map(|id| state.workspaces.get(id).cloned())
            .collect())
    }
    pub(super) async fn create_workspace_inner(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        let now = Timestamp::now();
        let workspace = Workspace {
            id: generated_workspace_id(),
            name: input.name,
            created_by: input.created_by.clone(),
            archived_at: None,
            created_at: now,
            updated_at: now,
            registry_url: None,
        };
        let mut state = self.state.write().unwrap();
        state
            .workspaces
            .insert(workspace.id.clone(), workspace.clone());
        state.memberships.insert(
            (workspace.id.clone(), input.created_by.clone()),
            WorkspaceMembership {
                workspace_id: workspace.id.clone(),
                user_id: input.created_by,
                role: WorkspaceRole::Owner,
            },
        );
        Ok(workspace)
    }
    pub(super) async fn delete_workspace_inner(&self, id: &str) -> Result<(), ServiceError> {
        let mut state = self.state.write().unwrap();
        state.workspaces.remove(id);
        state
            .memberships
            .retain(|(workspace, _), _| workspace != id);
        state
            .invitations
            .retain(|(workspace, _), _| workspace != id);
        Ok(())
    }
    pub(super) async fn provision_default_workspace_inner(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        let mut state = self.state.write().unwrap();
        if let Some(id) = state.defaults.get(&input.created_by) {
            return Ok(ProvisionedWorkspace {
                workspace: state.workspaces.get(id).unwrap().clone(),
                created: false,
            });
        }
        let now = Timestamp::now();
        let workspace = Workspace {
            id: generated_workspace_id(),
            name: input.name,
            created_by: input.created_by.clone(),
            archived_at: None,
            created_at: now,
            updated_at: now,
            registry_url: None,
        };
        state
            .defaults
            .insert(input.created_by.clone(), workspace.id.clone());
        state
            .workspaces
            .insert(workspace.id.clone(), workspace.clone());
        state.memberships.insert(
            (workspace.id.clone(), input.created_by.clone()),
            WorkspaceMembership {
                workspace_id: workspace.id.clone(),
                user_id: input.created_by,
                role: WorkspaceRole::Owner,
            },
        );
        Ok(ProvisionedWorkspace {
            workspace,
            created: true,
        })
    }
    pub(super) async fn update_workspace_inner(
        &self,
        id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let Some(workspace) = state.workspaces.get_mut(id) else {
            return Ok(None);
        };
        if workspace.archived_at.is_some() {
            return Ok(None);
        };
        workspace.name = input.name;
        workspace.updated_at = Timestamp::now();
        Ok(Some(workspace.clone()))
    }
    pub(super) async fn set_registry_url_inner(
        &self,
        id: &str,
        registry_url: Option<String>,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let Some(workspace) = state.workspaces.get_mut(id) else {
            return Ok(None);
        };
        if workspace.archived_at.is_some() {
            return Ok(None);
        };
        workspace.registry_url = registry_url;
        workspace.updated_at = Timestamp::now();
        Ok(Some(workspace.clone()))
    }
    pub(super) async fn archive_workspace_inner(
        &self,
        id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().unwrap();
        let Some(workspace) = state.workspaces.get_mut(id) else {
            return Ok(None);
        };
        workspace.archived_at.get_or_insert_with(Timestamp::now);
        workspace.updated_at = Timestamp::now();
        Ok(Some(workspace.clone()))
    }
}
