use super::queries::membership;
use crate::{
    error::ServiceError,
    workspaces::{WorkspaceMembership, WorkspaceRole},
};
use sqlx::PgPool;

pub(super) async fn get_membership(
    pool: &PgPool,
    w: &str,
    u: &str,
) -> Result<Option<WorkspaceMembership>, ServiceError> {
    sqlx::query_as::<_,(String,String,String)>("SELECT workspace_id,user_id,role FROM workspace_memberships WHERE workspace_id=$1 AND user_id=$2").bind(w).bind(u).fetch_optional(pool).await.map(|r|r.map(membership)).map_err(ServiceError::from)
}
pub(super) async fn upsert_membership(
    pool: &PgPool,
    m: WorkspaceMembership,
) -> Result<WorkspaceMembership, ServiceError> {
    sqlx::query("INSERT INTO workspace_memberships(workspace_id,user_id,role) VALUES($1,$2,$3) ON CONFLICT(workspace_id,user_id) DO UPDATE SET role=EXCLUDED.role,updated_at=NOW()").bind(&m.workspace_id).bind(&m.user_id).bind(m.role.as_str()).execute(pool).await?;
    Ok(m)
}
pub(super) async fn update_membership(
    pool: &PgPool,
    w: &str,
    u: &str,
    r: WorkspaceRole,
) -> Result<Option<WorkspaceMembership>, ServiceError> {
    if get_membership(pool, w, u).await?.is_none() {
        return Ok(None);
    };
    upsert_membership(
        pool,
        WorkspaceMembership {
            workspace_id: w.into(),
            user_id: u.into(),
            role: r,
        },
    )
    .await
    .map(Some)
}
pub(super) async fn delete_membership(
    pool: &PgPool,
    w: &str,
    u: &str,
) -> Result<Option<WorkspaceMembership>, ServiceError> {
    let m = get_membership(pool, w, u).await?;
    if m.is_some() {
        sqlx::query("DELETE FROM workspace_memberships WHERE workspace_id=$1 AND user_id=$2")
            .bind(w)
            .bind(u)
            .execute(pool)
            .await?;
    }
    Ok(m)
}
pub(super) async fn delete_user(pool: &PgPool, u: &str) -> Result<(), ServiceError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM workspace_memberships WHERE user_id=$1")
        .bind(u)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM user_default_workspaces WHERE user_id=$1")
        .bind(u)
        .execute(&mut *tx)
        .await?;
    Ok(tx.commit().await?)
}
