mod agent_modes;
#[cfg(test)]
mod agent_modes_tests;
mod grant_writes;
#[cfg(test)]
mod grant_writes_tests;

use async_trait::async_trait;

use crate::{
    authorization::{
        grants::Grant,
        stored_grant::{AgentMode, NewGrant, StoredGrant},
    },
    error::ServiceError,
    workspaces::{GrantRepository, InMemoryWorkspaceRepository},
};

#[async_trait]
impl GrantRepository for InMemoryWorkspaceRepository {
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
    async fn list_principal_workspaces(
        &self,
        principal: &str,
    ) -> Result<Vec<String>, ServiceError> {
        Ok(self.principal_workspaces_inner(principal))
    }
    async fn list_grants(&self, workspace: &str) -> Result<Vec<StoredGrant>, ServiceError> {
        Ok(self.list_grants_inner(workspace))
    }
    async fn add_grant(
        &self,
        workspace: &str,
        grant: NewGrant,
    ) -> Result<StoredGrant, ServiceError> {
        self.add_grant_inner(workspace, grant)
    }
    async fn delete_grant(&self, workspace: &str, id: &str) -> Result<bool, ServiceError> {
        Ok(self.delete_grant_inner(workspace, id))
    }
    async fn reset_member_access(&self, workspace: &str, user: &str) -> Result<bool, ServiceError> {
        Ok(self.reset_member_access_inner(workspace, user))
    }
    async fn list_agent_modes(&self, workspace: &str) -> Result<Vec<AgentMode>, ServiceError> {
        Ok(self.list_agent_modes_inner(workspace))
    }
    async fn put_agent_mode(&self, workspace: &str, mode: AgentMode) -> Result<(), ServiceError> {
        self.put_agent_mode_inner(workspace, mode)
    }
    async fn delete_agent_mode(&self, workspace: &str, agent: &str) -> Result<bool, ServiceError> {
        Ok(self.delete_agent_mode_inner(workspace, agent))
    }
}
