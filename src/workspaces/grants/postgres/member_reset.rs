use sqlx::PgPool;

use crate::error::ServiceError;

/// Resets the member and drops its person rows in one transaction. False when the
/// member is not in the workspace (the transaction then rolls back).
pub(super) async fn reset_member_access(
    pool: &PgPool,
    workspace: &str,
    user: &str,
) -> Result<bool, ServiceError> {
    let mut tx = pool.begin().await?;
    let updated = sqlx::query(
        "UPDATE workspace_memberships SET permissions_mode = 'default_full' \
         WHERE workspace_id = $1 AND user_id = $2",
    )
    .bind(workspace)
    .bind(user)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query(
        "DELETE FROM workspace_grants WHERE workspace_id = $1 AND principal_kind = 'person' AND member_user_id = $2",
    )
    .bind(workspace)
    .bind(user)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}
