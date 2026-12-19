mod agent_modes;
mod rows;

use sqlx::PgPool;

use crate::workspaces::postgres::{
    member_access::{grant_from_row, GrantRow},
    PostgresWorkspaceRepository,
};
use crate::{
    authorization::{
        grants::Grant,
        stored_grant::{AgentMode, NewGrant, StoredGrant},
    },
    error::ServiceError,
    workspaces::GrantRepository,
};

/// Reads the grant rows of an agent or key principal. The kind is a constant of
/// the caller, never user input. A row that does not read fails the request.
async fn get_principal_grants(
    pool: &PgPool,
    workspace: &str,
    kind: &'static str,
    principal: &str,
) -> Result<Vec<Grant>, ServiceError> {
    let rows = sqlx::query_as::<_, GrantRow>(
        "SELECT action, resource_type, systems, environments FROM workspace_grants \
         WHERE workspace_id = $1 AND principal_kind = $2 AND principal_id = $3",
    )
    .bind(workspace)
    .bind(kind)
    .bind(principal)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(grant_from_row).collect()
}

#[async_trait::async_trait]
impl GrantRepository for PostgresWorkspaceRepository {
    async fn get_agent_grants(
        &self,
        workspace: &str,
        agent: &str,
    ) -> Result<Vec<Grant>, ServiceError> {
        get_principal_grants(&self.pool, workspace, "agent", agent).await
    }
    async fn get_key_grants(&self, workspace: &str, key: &str) -> Result<Vec<Grant>, ServiceError> {
        get_principal_grants(&self.pool, workspace, "key", key).await
    }
    async fn list_grants(&self, workspace: &str) -> Result<Vec<StoredGrant>, ServiceError> {
        rows::list_grants(&self.pool, workspace).await
    }
    async fn add_grant(
        &self,
        workspace: &str,
        grant: NewGrant,
    ) -> Result<StoredGrant, ServiceError> {
        rows::add_grant(&self.pool, workspace, grant).await
    }
    async fn delete_grant(&self, workspace: &str, id: &str) -> Result<bool, ServiceError> {
        rows::delete_grant(&self.pool, workspace, id).await
    }
    async fn list_agent_modes(&self, workspace: &str) -> Result<Vec<AgentMode>, ServiceError> {
        agent_modes::list_agent_modes(&self.pool, workspace).await
    }
    async fn put_agent_mode(&self, workspace: &str, mode: AgentMode) -> Result<(), ServiceError> {
        agent_modes::put_agent_mode(&self.pool, workspace, mode).await
    }
    async fn delete_agent_mode(&self, workspace: &str, agent: &str) -> Result<bool, ServiceError> {
        agent_modes::delete_agent_mode(&self.pool, workspace, agent).await
    }
}
