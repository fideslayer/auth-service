#[cfg(test)]
mod in_memory;
mod postgres;

use async_trait::async_trait;

use crate::{authorization::grants::Grant, error::ServiceError};

/// The grant rows of agents and keys. Split from `WorkspaceRepository` by concern.
#[async_trait]
pub trait GrantRepository: Send + Sync {
    /// The rows of an agent: `workspace_grants` with principal kind `agent`.
    async fn get_agent_grants(
        &self,
        workspace_id: &str,
        agent_principal_id: &str,
    ) -> Result<Vec<Grant>, ServiceError>;
    /// The rows of a workspace key: `workspace_grants` with principal kind `key`.
    async fn get_key_grants(
        &self,
        workspace_id: &str,
        key_principal_id: &str,
    ) -> Result<Vec<Grant>, ServiceError>;
}
