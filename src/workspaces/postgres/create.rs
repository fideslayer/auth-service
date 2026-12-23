use super::{
    generated_workspace_id,
    workspace_row::{workspace_from, WorkspaceRow},
};
use crate::{
    error::ServiceError,
    workspaces::{CreateWorkspaceInput, Workspace},
};
use sqlx::PgPool;

pub(super) async fn create_workspace(
    pool: &PgPool,
    input: CreateWorkspaceInput,
) -> Result<Workspace, ServiceError> {
    let mut tx = pool.begin().await?;
    let id = generated_workspace_id();
    let row=sqlx::query_as::<_,WorkspaceRow>("INSERT INTO workspaces(id,name,created_by) VALUES($1,$2,$3) RETURNING id,name,created_by,archived_at,created_at,updated_at,registry_url").bind(&id).bind(&input.name).bind(&input.created_by).fetch_one(&mut *tx).await?;
    sqlx::query("INSERT INTO workspace_memberships(workspace_id,user_id,role) VALUES($1,$2,$3)")
        .bind(&id)
        .bind(&input.created_by)
        .bind("owner")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(workspace_from(row)?)
}
