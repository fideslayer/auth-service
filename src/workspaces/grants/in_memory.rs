use async_trait::async_trait;

use crate::workspaces::InMemoryWorkspaceRepository;
use crate::{authorization::grants::Grant, error::ServiceError, workspaces::GrantRepository};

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
}
