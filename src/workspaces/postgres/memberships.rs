use super::queries::membership;
use crate::{
    error::ServiceError,
    workspaces::{SoleOwnedWorkspace, WorkspaceMembership, WorkspaceRole},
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
pub(super) async fn sole_owned_workspaces(
    pool: &PgPool,
    u: &str,
) -> Result<Vec<SoleOwnedWorkspace>, ServiceError> {
    let rows = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT w.id, w.registry_url FROM workspace_memberships m JOIN workspaces w ON w.id=m.workspace_id WHERE m.user_id=$1 AND m.role='owner' AND NOT EXISTS (SELECT 1 FROM workspace_memberships o WHERE o.workspace_id=m.workspace_id AND o.role='owner' AND o.user_id<>$1) ORDER BY w.id",
    )
    .bind(u)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, registry_url)| SoleOwnedWorkspace { id, registry_url })
        .collect())
}
pub(super) async fn delete_user(pool: &PgPool, u: &str) -> Result<Vec<String>, ServiceError> {
    let mut tx = pool.begin().await?;
    // Lock the user's workspaces in id order first. Two co-owners who delete at once then run one
    // after the other, and the second sees the first one's membership gone and deletes the workspace.
    sqlx::query(
        "SELECT w.id FROM workspaces w WHERE w.id IN (SELECT workspace_id FROM workspace_memberships WHERE user_id=$1 AND role='owner') ORDER BY w.id FOR UPDATE",
    )
    .bind(u)
    .fetch_all(&mut *tx)
    .await?;
    let sole_owned = sqlx::query_scalar::<_, String>(
        "SELECT m.workspace_id FROM workspace_memberships m WHERE m.user_id=$1 AND m.role='owner' AND NOT EXISTS (SELECT 1 FROM workspace_memberships o WHERE o.workspace_id=m.workspace_id AND o.role='owner' AND o.user_id<>$1)",
    )
    .bind(u)
    .fetch_all(&mut *tx)
    .await?;
    // The default link restricts workspace deletion, so it goes first; the rest cascades.
    sqlx::query("DELETE FROM user_default_workspaces WHERE user_id=$1 OR workspace_id = ANY($2)")
        .bind(u)
        .bind(&sole_owned)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM workspaces WHERE id = ANY($1)")
        .bind(&sole_owned)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM workspace_memberships WHERE user_id=$1")
        .bind(u)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM workspace_invitation_records WHERE invited_by=$1")
        .bind(u)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(sole_owned)
}
