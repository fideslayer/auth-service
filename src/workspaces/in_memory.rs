mod defaults;

use super::{
    postgres::generated_workspace_id, CreateWorkspaceInput, ProvisionedWorkspace,
    UpdateWorkspaceInput, Workspace, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};
use crate::error::ServiceError;
use async_trait::async_trait;
use chrono::Utc;
use std::{collections::HashMap, sync::RwLock};

#[derive(Default)]
pub struct InMemoryWorkspaceRepository {
    state: RwLock<InMemoryWorkspaceState>,
}
#[derive(Default)]
pub(super) struct InMemoryWorkspaceState {
    workspaces: HashMap<String, Workspace>,
    defaults: HashMap<String, String>,
    memberships: HashMap<(String, String), WorkspaceMembership>,
}
impl InMemoryWorkspaceRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn seed_workspace(&self, w: Workspace) {
        self.state
            .write()
            .unwrap()
            .workspaces
            .insert(w.id.clone(), w);
    }
    pub fn seed_membership(&self, m: WorkspaceMembership) {
        self.state
            .write()
            .unwrap()
            .memberships
            .insert((m.workspace_id.clone(), m.user_id.clone()), m);
    }
}
#[async_trait]
impl WorkspaceRepository for InMemoryWorkspaceRepository {
    async fn get_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        Ok(self.state.read().unwrap().workspaces.get(id).cloned())
    }
    async fn get_workspaces(&self, ids: &[String]) -> Result<Vec<Workspace>, ServiceError> {
        let s = self.state.read().unwrap();
        Ok(ids
            .iter()
            .filter_map(|id| s.workspaces.get(id).cloned())
            .collect())
    }
    async fn list_user_workspaces(&self, user: &str) -> Result<Vec<Workspace>, ServiceError> {
        let s = self.state.read().unwrap();
        Ok(s.memberships
            .values()
            .filter(|m| m.user_id == user)
            .filter_map(|m| s.workspaces.get(&m.workspace_id))
            .filter(|w| w.archived_at.is_none())
            .cloned()
            .collect())
    }
    async fn get_membership(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        Ok(self
            .state
            .read()
            .unwrap()
            .memberships
            .get(&(w.into(), u.into()))
            .cloned())
    }
    async fn list_memberships(&self, w: &str) -> Result<Vec<WorkspaceMembership>, ServiceError> {
        Ok(self
            .state
            .read()
            .unwrap()
            .memberships
            .values()
            .filter(|m| m.workspace_id == w)
            .cloned()
            .collect())
    }
    async fn upsert_membership(
        &self,
        m: WorkspaceMembership,
    ) -> Result<WorkspaceMembership, ServiceError> {
        self.state
            .write()
            .unwrap()
            .memberships
            .insert((m.workspace_id.clone(), m.user_id.clone()), m.clone());
        Ok(m)
    }
    async fn update_membership(
        &self,
        w: &str,
        u: &str,
        r: WorkspaceRole,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        let mut s = self.state.write().unwrap();
        let Some(m) = s.memberships.get_mut(&(w.into(), u.into())) else {
            return Ok(None);
        };
        m.role = r;
        Ok(Some(m.clone()))
    }
    async fn delete_membership(
        &self,
        w: &str,
        u: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        Ok(self
            .state
            .write()
            .unwrap()
            .memberships
            .remove(&(w.into(), u.into())))
    }
    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        let now = Utc::now();
        let w = Workspace {
            id: generated_workspace_id(),
            name: input.name,
            created_by: input.created_by.clone(),
            archived_at: None,
            created_at: now,
            updated_at: now,
        };
        let mut s = self.state.write().unwrap();
        s.memberships.insert(
            (w.id.clone(), input.created_by.clone()),
            WorkspaceMembership {
                workspace_id: w.id.clone(),
                user_id: input.created_by,
                role: WorkspaceRole::Owner,
            },
        );
        s.workspaces.insert(w.id.clone(), w.clone());
        Ok(w)
    }
    async fn delete_workspace(&self, id: &str) -> Result<(), ServiceError> {
        let mut s = self.state.write().unwrap();
        s.workspaces.remove(id);
        s.memberships.retain(|(w, _), _| w != id);
        Ok(())
    }
    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        let mut s = self.state.write().unwrap();
        if let Some(id) = s.defaults.get(&input.created_by) {
            return Ok(ProvisionedWorkspace {
                workspace: s.workspaces.get(id).unwrap().clone(),
                created: false,
            });
        }
        let now = Utc::now();
        let w = Workspace {
            id: generated_workspace_id(),
            name: input.name,
            created_by: input.created_by.clone(),
            archived_at: None,
            created_at: now,
            updated_at: now,
        };
        s.workspaces.insert(w.id.clone(), w.clone());
        s.defaults.insert(input.created_by.clone(), w.id.clone());
        s.memberships.insert(
            (w.id.clone(), input.created_by.clone()),
            WorkspaceMembership {
                workspace_id: w.id.clone(),
                user_id: input.created_by,
                role: WorkspaceRole::Owner,
            },
        );
        Ok(ProvisionedWorkspace {
            workspace: w,
            created: true,
        })
    }
    async fn update_workspace(
        &self,
        id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut s = self.state.write().unwrap();
        let Some(w) = s.workspaces.get_mut(id) else {
            return Ok(None);
        };
        if w.archived_at.is_some() {
            return Ok(None);
        }
        w.name = input.name;
        w.updated_at = Utc::now();
        Ok(Some(w.clone()))
    }
    async fn archive_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        let mut s = self.state.write().unwrap();
        let Some(w) = s.workspaces.get_mut(id) else {
            return Ok(None);
        };
        w.archived_at.get_or_insert_with(Utc::now);
        w.updated_at = Utc::now();
        Ok(Some(w.clone()))
    }
}
