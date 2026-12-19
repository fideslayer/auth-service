use sqlx::PgPool;

use super::super::postgres::{
    member_access::{grant_from_row, GrantRow},
    PostgresWorkspaceRepository,
};
use crate::{authorization::grants::Grant, error::ServiceError, workspaces::GrantRepository};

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
    async fn get_agent_grants(&self, w: &str, a: &str) -> Result<Vec<Grant>, ServiceError> {
        get_principal_grants(&self.pool, w, "agent", a).await
    }
    async fn get_key_grants(&self, w: &str, k: &str) -> Result<Vec<Grant>, ServiceError> {
        get_principal_grants(&self.pool, w, "key", k).await
    }
}
