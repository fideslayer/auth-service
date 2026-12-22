use crate::error::ServiceError;

use super::workspace_row::WorkspaceRow;
use super::{generated_workspace_id, PostgresWorkspaceRepository};
use crate::workspaces::{
    CreateWorkspaceInput, UpdateWorkspaceInput, Workspace, WorkspaceMembership, WorkspaceRole,
};

pub(super) async fn get_workspace(
    repository: &PostgresWorkspaceRepository,
    workspace_id: &str,
) -> Result<Option<Workspace>, ServiceError> {
    sqlx::query_as::<_, WorkspaceRow>(
        "SELECT id, name, created_by, archived_at, created_at, updated_at, registry_url FROM workspaces WHERE id = $1",
    )
    .bind(workspace_id)
    .fetch_optional(&repository.pool)
    .await
    .map(|row| row.map(Workspace::from))
    .map_err(ServiceError::from)
}

pub(super) async fn get_workspaces(
    repository: &PostgresWorkspaceRepository,
    workspace_ids: &[String],
) -> Result<Vec<Workspace>, ServiceError> {
    if workspace_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, WorkspaceRow>(
        "SELECT id, name, created_by, archived_at, created_at, updated_at, registry_url FROM workspaces WHERE id = ANY($1) ORDER BY created_at ASC",
    )
    .bind(workspace_ids)
    .fetch_all(&repository.pool)
    .await
    .map(|rows| rows.into_iter().map(Workspace::from).collect())
    .map_err(ServiceError::from)
}

pub(super) async fn create_workspace(
    repository: &PostgresWorkspaceRepository,
    input: CreateWorkspaceInput,
) -> Result<Workspace, ServiceError> {
    sqlx::query_as::<_, WorkspaceRow>(
        "INSERT INTO workspaces (id, name, created_by) VALUES ($1, $2, $3) RETURNING id, name, created_by, archived_at, created_at, updated_at, registry_url",
    )
    .bind(generated_workspace_id())
    .bind(input.name)
    .bind(input.created_by)
    .fetch_one(&repository.pool)
    .await
    .map(Workspace::from)
    .map_err(ServiceError::from)
}

pub(super) async fn delete_workspace(
    repository: &PostgresWorkspaceRepository,
    workspace_id: &str,
) -> Result<(), ServiceError> {
    sqlx::query("DELETE FROM workspaces WHERE id = $1")
        .bind(workspace_id)
        .execute(&repository.pool)
        .await?;
    Ok(())
}

pub(super) async fn update_workspace(
    repository: &PostgresWorkspaceRepository,
    workspace_id: &str,
    input: UpdateWorkspaceInput,
) -> Result<Option<Workspace>, ServiceError> {
    sqlx::query_as::<_, WorkspaceRow>(
        "UPDATE workspaces SET name = $2, updated_at = NOW() WHERE id = $1 AND archived_at IS NULL RETURNING id, name, created_by, archived_at, created_at, updated_at, registry_url",
    )
    .bind(workspace_id)
    .bind(input.name)
    .fetch_optional(&repository.pool)
    .await
    .map(|row| row.map(Workspace::from))
    .map_err(ServiceError::from)
}

pub(super) async fn set_registry_url(
    repository: &PostgresWorkspaceRepository,
    workspace_id: &str,
    registry_url: Option<String>,
) -> Result<Option<Workspace>, ServiceError> {
    sqlx::query_as::<_, WorkspaceRow>(
        "UPDATE workspaces SET registry_url = $2, updated_at = NOW() WHERE id = $1 AND archived_at IS NULL RETURNING id, name, created_by, archived_at, created_at, updated_at, registry_url",
    )
    .bind(workspace_id)
    .bind(registry_url)
    .fetch_optional(&repository.pool)
    .await
    .map(|row| row.map(Workspace::from))
    .map_err(ServiceError::from)
}

pub(super) async fn archive_workspace(
    repository: &PostgresWorkspaceRepository,
    workspace_id: &str,
) -> Result<Option<Workspace>, ServiceError> {
    sqlx::query_as::<_, WorkspaceRow>(
        "UPDATE workspaces SET archived_at = COALESCE(archived_at, NOW()), updated_at = NOW() WHERE id = $1 RETURNING id, name, created_by, archived_at, created_at, updated_at, registry_url",
    )
    .bind(workspace_id)
    .fetch_optional(&repository.pool)
    .await
    .map(|row| row.map(Workspace::from))
    .map_err(ServiceError::from)
}

pub(super) fn membership(row: (String, String, String)) -> WorkspaceMembership {
    let (w, u, r) = row;
    WorkspaceMembership {
        workspace_id: w,
        user_id: u,
        role: if r == "owner" {
            WorkspaceRole::Owner
        } else {
            WorkspaceRole::Member
        },
    }
}
