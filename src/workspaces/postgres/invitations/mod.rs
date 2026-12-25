use sqlx::PgPool;

use crate::{error::ServiceError, workspaces::WorkspaceInvitation};

// `xmax = 0` is true only for a freshly inserted row, not one the conflict branch updated.
// Uses only the 202612150001 columns, so it runs before and after 202612190001.
pub(super) async fn upsert_invitation(
    pool: &PgPool,
    invitation: WorkspaceInvitation,
) -> Result<bool, ServiceError> {
    let inserted = sqlx::query_scalar::<_, bool>(
        "INSERT INTO workspace_invitations (workspace_id, email, role, invited_by) VALUES ($1, $2, $3, $4) ON CONFLICT (workspace_id, email) DO UPDATE SET role = EXCLUDED.role, invited_by = EXCLUDED.invited_by, created_at = NOW() RETURNING (xmax = 0) AS inserted",
    )
    .bind(&invitation.workspace_id)
    .bind(&invitation.email)
    .bind(invitation.role.as_str())
    .bind(&invitation.invited_by)
    .fetch_one(pool)
    .await?;
    Ok(inserted)
}

// One statement, so the delete and the membership insert commit together or not at all.
// DO NOTHING keeps an existing membership, so a claimed invite never demotes an owner.
// Returns every claimed workspace id, including ones where the membership already existed.
pub(super) async fn claim_invitations(
    pool: &PgPool,
    email: &str,
    user_id: &str,
) -> Result<Vec<String>, ServiceError> {
    sqlx::query_scalar::<_, String>(
        "WITH claimed AS (
             DELETE FROM workspace_invitations AS i
             USING workspaces AS w
             WHERE w.id = i.workspace_id AND w.archived_at IS NULL AND i.email = $1
             RETURNING i.workspace_id, i.role
         ),
         added AS (
             INSERT INTO workspace_memberships (workspace_id, user_id, role)
             SELECT workspace_id, $2::text, role FROM claimed
             ON CONFLICT (workspace_id, user_id) DO NOTHING
         )
         SELECT workspace_id FROM claimed",
    )
    .bind(email)
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(ServiceError::from)
}

#[cfg(test)]
pub(in crate::workspaces::postgres) mod test_support;

#[cfg(test)]
pub(in crate::workspaces::postgres) mod tests;
