use crate::error::ServiceError;

use super::workspace_row::{workspace_from, WorkspaceRow};
use super::{generated_workspace_id, PostgresWorkspaceRepository};
use crate::workspaces::{CreateWorkspaceInput, ProvisionedWorkspace, Workspace};
use sqlx::PgPool;

pub(super) async fn provision_default_workspace(
    repository: &PostgresWorkspaceRepository,
    input: CreateWorkspaceInput,
) -> Result<ProvisionedWorkspace, ServiceError> {
    let mut tx = repository.pool.begin().await?;
    if let Some(row) = sqlx::query_as::<_, WorkspaceRow>(
        "SELECT w.id, w.name, w.created_by, w.archived_at, w.created_at, w.updated_at, w.registry_url FROM user_default_workspaces d JOIN workspaces w ON w.id = d.workspace_id WHERE d.user_id = $1 FOR UPDATE",
    )
    .bind(&input.created_by)
    .fetch_optional(&mut *tx)
    .await?
    {
        tx.commit().await?;
        return Ok(ProvisionedWorkspace {
            workspace: workspace_from(row)?,
            created: false,
        });
    }

    let workspace_id = generated_workspace_id();
    let row = sqlx::query_as::<_, WorkspaceRow>(
        "INSERT INTO workspaces (id, name, created_by) VALUES ($1, $2, $3) RETURNING id, name, created_by, archived_at, created_at, updated_at, registry_url",
    )
    .bind(&workspace_id)
    .bind(&input.name)
    .bind(&input.created_by)
    .fetch_one(&mut *tx)
    .await?;
    let inserted = sqlx::query(
        "INSERT INTO user_default_workspaces (user_id, workspace_id) VALUES ($1, $2) ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(&input.created_by)
    .bind(&workspace_id)
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 1 {
        sqlx::query(
            "INSERT INTO workspace_memberships (workspace_id, user_id, role) VALUES ($1, $2, $3)",
        )
        .bind(&workspace_id)
        .bind(&input.created_by)
        .bind("owner")
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(ProvisionedWorkspace {
            workspace: workspace_from(row)?,
            created: true,
        });
    }

    let existing = sqlx::query_as::<_, WorkspaceRow>(
        "SELECT w.id, w.name, w.created_by, w.archived_at, w.created_at, w.updated_at, w.registry_url FROM user_default_workspaces d JOIN workspaces w ON w.id = d.workspace_id WHERE d.user_id = $1",
    )
    .bind(&input.created_by)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ProvisionedWorkspace {
        workspace: workspace_from(existing)?,
        created: false,
    })
}

pub(super) async fn get_default_workspace(
    pool: &PgPool,
    user_id: &str,
) -> Result<Option<Workspace>, ServiceError> {
    let row = sqlx::query_as::<_, WorkspaceRow>(
        "SELECT w.id, w.name, w.created_by, w.archived_at, w.created_at, w.updated_at, w.registry_url FROM user_default_workspaces d JOIN workspaces w ON w.id = d.workspace_id WHERE d.user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(workspace_from).transpose()?)
}
