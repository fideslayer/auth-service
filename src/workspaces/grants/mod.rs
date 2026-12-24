#[cfg(test)]
mod in_memory;
mod postgres;

use async_trait::async_trait;

use crate::{
    authorization::{
        grants::Grant,
        stored_grant::{AgentMode, NewGrant, StoredGrant},
    },
    error::ServiceError,
};

/// The grant rows and agent modes of a workspace. Split from `WorkspaceRepository`
/// by concern.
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
    /// The active workspaces where the principal is an agent (a mode row) or a key (rows).
    /// A person never counts: a member is found by its membership.
    async fn list_principal_workspaces(
        &self,
        principal_id: &str,
    ) -> Result<Vec<String>, ServiceError>;
    /// Every grant row of the workspace, with ids.
    async fn list_grants(&self, workspace_id: &str) -> Result<Vec<StoredGrant>, ServiceError>;
    /// Writes one grant row. A person grant makes the member `custom`. An agent
    /// grant needs the agent in `custom` mode (conflict else). A duplicate row is
    /// a conflict. A person who is not a member is not found.
    async fn add_grant(
        &self,
        workspace_id: &str,
        grant: NewGrant,
    ) -> Result<StoredGrant, ServiceError>;
    /// Removes one grant row. False when the workspace has no such row.
    async fn delete_grant(&self, workspace_id: &str, grant_id: &str) -> Result<bool, ServiceError>;
    /// Sets the member's `permissions_mode` to `default_full` and drops every person row
    /// of that member. False when the member is not in the workspace.
    async fn reset_member_access(
        &self,
        workspace_id: &str,
        user_id: &str,
    ) -> Result<bool, ServiceError>;
    async fn list_agent_modes(&self, workspace_id: &str) -> Result<Vec<AgentMode>, ServiceError>;
    /// Sets an agent's mode and person. The person must be a member (not found
    /// else), and the agent id must not be a member (conflict else). The mode
    /// `default` drops the agent's rows.
    async fn put_agent_mode(&self, workspace_id: &str, mode: AgentMode)
        -> Result<(), ServiceError>;
    /// Removes the agent's mode and rows. False when the agent has no mode row.
    async fn delete_agent_mode(
        &self,
        workspace_id: &str,
        agent_principal_id: &str,
    ) -> Result<bool, ServiceError>;
}
