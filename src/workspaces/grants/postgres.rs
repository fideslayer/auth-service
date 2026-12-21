mod agent_modes;
mod member_reset;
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

/// The active workspaces where the principal has an agent mode row or key rows.
async fn principal_workspaces(pool: &PgPool, principal: &str) -> Result<Vec<String>, ServiceError> {
    Ok(sqlx::query_scalar(
        "SELECT w.id FROM workspaces w WHERE w.archived_at IS NULL AND (EXISTS (SELECT 1 FROM agent_permission_modes m WHERE m.workspace_id = w.id AND m.agent_principal_id = $1) OR EXISTS (SELECT 1 FROM workspace_grants g WHERE g.workspace_id = w.id AND g.principal_kind = 'key' AND g.principal_id = $1)) ORDER BY w.id",
    )
    .bind(principal)
    .fetch_all(pool)
    .await?)
}

#[async_trait::async_trait]
impl GrantRepository for PostgresWorkspaceRepository {
    async fn list_principal_workspaces(
        &self,
        principal: &str,
    ) -> Result<Vec<String>, ServiceError> {
        principal_workspaces(&self.pool, principal).await
    }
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
    async fn reset_member_access(&self, workspace: &str, user: &str) -> Result<bool, ServiceError> {
        member_reset::reset_member_access(&self.pool, workspace, user).await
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
