use async_trait::async_trait;

use crate::{
    authorization::{
        grants::Grant,
        stored_grant::{AgentMode, NewGrant, StoredGrant},
    },
    error::ServiceError,
    workspaces::{GrantRepository, InMemoryWorkspaceRepository},
};

fn not_supported() -> ServiceError {
    ServiceError::Configuration("the in-memory store does not write grants yet".into())
}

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
    async fn list_grants(&self, _workspace: &str) -> Result<Vec<StoredGrant>, ServiceError> {
        Err(not_supported())
    }
    async fn add_grant(
        &self,
        _workspace: &str,
        _grant: NewGrant,
    ) -> Result<StoredGrant, ServiceError> {
        Err(not_supported())
    }
    async fn delete_grant(&self, _workspace: &str, _id: &str) -> Result<bool, ServiceError> {
        Err(not_supported())
    }
    async fn list_agent_modes(&self, _workspace: &str) -> Result<Vec<AgentMode>, ServiceError> {
        Err(not_supported())
    }
    async fn put_agent_mode(&self, _workspace: &str, _mode: AgentMode) -> Result<(), ServiceError> {
        Err(not_supported())
    }
    async fn delete_agent_mode(
        &self,
        _workspace: &str,
        _agent: &str,
    ) -> Result<bool, ServiceError> {
        Err(not_supported())
    }
}
