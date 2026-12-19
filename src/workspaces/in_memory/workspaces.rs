use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess},
    grants::Grant,
};
use async_trait::async_trait;

use super::InMemoryWorkspaceRepository;
use crate::error::ServiceError;
use crate::workspaces::{
    CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
    WorkspaceInvitation, WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};

#[async_trait]
impl WorkspaceRepository for InMemoryWorkspaceRepository {
    async fn get_agent_access(
        &self,
        workspace: &str,
        agent: &str,
    ) -> Result<Option<AgentAccess>, ServiceError> {
        InMemoryWorkspaceRepository::get_agent_access(self, workspace, agent).await
    }
    async fn get_agent_grants(
        &self,
        workspace: &str,
        agent: &str,
    ) -> Result<Vec<Grant>, ServiceError> {
        Ok(self.principal_grants(workspace, "agent", agent))
    }
    async fn get_key_grants(&self, workspace: &str, key: &str) -> Result<Vec<Grant>, ServiceError> {
        Ok(self.principal_grants(workspace, "key", key))
    }
    async fn count_memberships(&self, workspace: &str) -> Result<usize, ServiceError> {
        InMemoryWorkspaceRepository::count_memberships(self, workspace).await
    }
    async fn get_member_access(
        &self,
        workspace: &str,
        user: &str,
    ) -> Result<Option<MemberAccess>, ServiceError> {
        InMemoryWorkspaceRepository::get_member_access(self, workspace, user).await
    }
    async fn get_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        self.get_workspace_inner(id).await
    }
    async fn get_workspaces(&self, ids: &[String]) -> Result<Vec<Workspace>, ServiceError> {
        self.get_workspaces_inner(ids).await
    }
    async fn list_user_workspaces(&self, user: &str) -> Result<Vec<Workspace>, ServiceError> {
        InMemoryWorkspaceRepository::list_user_workspaces(self, user).await
    }
    async fn get_membership(
        &self,
        workspace: &str,
        user: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        InMemoryWorkspaceRepository::get_membership(self, workspace, user).await
    }
    async fn list_memberships(
        &self,
        workspace: &str,
    ) -> Result<Vec<WorkspaceMembership>, ServiceError> {
        InMemoryWorkspaceRepository::list_memberships(self, workspace).await
    }
    async fn upsert_membership(
        &self,
        membership: WorkspaceMembership,
    ) -> Result<WorkspaceMembership, ServiceError> {
        InMemoryWorkspaceRepository::upsert_membership(self, membership).await
    }
    async fn update_membership(
        &self,
        workspace: &str,
        user: &str,
        role: WorkspaceRole,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        InMemoryWorkspaceRepository::update_membership(self, workspace, user, role).await
    }
    async fn delete_membership(
        &self,
        workspace: &str,
        user: &str,
    ) -> Result<Option<WorkspaceMembership>, ServiceError> {
        InMemoryWorkspaceRepository::delete_membership(self, workspace, user).await
    }
    async fn delete_user(&self, user: &str) -> Result<Vec<String>, ServiceError> {
        InMemoryWorkspaceRepository::delete_user(self, user).await
    }
    async fn upsert_invitation(
        &self,
        invitation: WorkspaceInvitation,
    ) -> Result<bool, ServiceError> {
        self.upsert_invitation_inner(invitation).await
    }
    async fn claim_invitations(
        &self,
        email: &str,
        user_id: &str,
    ) -> Result<Vec<String>, ServiceError> {
        self.claim_invitations_inner(email, user_id).await
    }
    async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, ServiceError> {
        self.create_workspace_inner(input).await
    }
    async fn delete_workspace(&self, id: &str) -> Result<(), ServiceError> {
        self.delete_workspace_inner(id).await
    }
    async fn get_default_workspace(
        &self,
        user_id: &str,
    ) -> Result<Option<Workspace>, ServiceError> {
        let state = self.state.read().unwrap();
        Ok(state
            .defaults
            .get(user_id)
            .and_then(|id| state.workspaces.get(id))
            .cloned())
    }
    async fn provision_default_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<ProvisionedWorkspace, ServiceError> {
        self.provision_default_workspace_inner(input).await
    }
    async fn update_workspace(
        &self,
        id: &str,
        input: UpdateWorkspaceInput,
    ) -> Result<Option<Workspace>, ServiceError> {
        self.update_workspace_inner(id, input).await
    }
    async fn set_registry_url(
        &self,
        id: &str,
        registry_url: Option<String>,
    ) -> Result<Option<Workspace>, ServiceError> {
        let mut state = self.state.write().unwrap();
        Ok(state
            .workspaces
            .get_mut(id)
            .filter(|w| w.archived_at.is_none())
            .map(|w| {
                w.registry_url = registry_url;
                w.updated_at = jiff::Timestamp::now();
                w.clone()
            }))
    }
    async fn archive_workspace(&self, id: &str) -> Result<Option<Workspace>, ServiceError> {
        self.archive_workspace_inner(id).await
    }
}
