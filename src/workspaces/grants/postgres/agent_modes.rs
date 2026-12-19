use sqlx::PgPool;

use crate::{
    authorization::{grant_rules::PermissionsMode, stored_grant::AgentMode},
    error::ServiceError,
};

fn mode_name(mode: PermissionsMode) -> &'static str {
    match mode {
        PermissionsMode::DefaultFull => "default",
        PermissionsMode::Custom => "custom",
    }
}

pub(super) async fn list_agent_modes(
    pool: &PgPool,
    workspace: &str,
) -> Result<Vec<AgentMode>, ServiceError> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT agent_principal_id, person_user_id, mode FROM agent_permission_modes \
         WHERE workspace_id = $1 ORDER BY agent_principal_id",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|(agent_principal_id, person_user_id, mode)| {
            let mode = match mode.as_str() {
                "default" => PermissionsMode::DefaultFull,
                "custom" => PermissionsMode::Custom,
                other => {
                    return Err(ServiceError::Configuration(format!(
                        "unknown agent mode {other}"
                    )))
                }
            };
            Ok(AgentMode {
                agent_principal_id,
                person_user_id,
                mode,
            })
        })
        .collect()
}

async fn is_member(
    tx: &mut sqlx::PgConnection,
    workspace: &str,
    user: &str,
) -> Result<bool, ServiceError> {
    Ok(sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM workspace_memberships WHERE workspace_id = $1 AND user_id = $2)",
    )
    .bind(workspace)
    .bind(user)
    .fetch_one(tx)
    .await?)
}

/// The person must be a member and the agent id must not be one. The mode
/// `default` drops the agent's rows in the same transaction.
pub(super) async fn put_agent_mode(
    pool: &PgPool,
    workspace: &str,
    mode: AgentMode,
) -> Result<(), ServiceError> {
    let mut tx = pool.begin().await?;
    if !is_member(&mut tx, workspace, &mode.person_user_id).await? {
        return Err(ServiceError::NotFound);
    }
    if is_member(&mut tx, workspace, &mode.agent_principal_id).await? {
        return Err(ServiceError::Conflict(
            "the agent id is a member of the workspace".into(),
        ));
    }
    if mode.mode == PermissionsMode::DefaultFull {
        sqlx::query(
            "SELECT 1 FROM agent_permission_modes WHERE workspace_id = $1 AND agent_principal_id = $2 FOR UPDATE",
        )
        .bind(workspace)
        .bind(&mode.agent_principal_id)
        .fetch_optional(&mut *tx)
        .await?;
        sqlx::query(
            "DELETE FROM workspace_grants WHERE workspace_id = $1 AND principal_kind = 'agent' AND principal_id = $2",
        )
        .bind(workspace)
        .bind(&mode.agent_principal_id)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query(
        "INSERT INTO agent_permission_modes (workspace_id, agent_principal_id, person_user_id, mode) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (workspace_id, agent_principal_id) \
         DO UPDATE SET person_user_id = EXCLUDED.person_user_id, mode = EXCLUDED.mode",
    )
    .bind(workspace)
    .bind(&mode.agent_principal_id)
    .bind(&mode.person_user_id)
    .bind(mode_name(mode.mode))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// The database trigger removes the agent's grant rows with the mode row.
pub(super) async fn delete_agent_mode(
    pool: &PgPool,
    workspace: &str,
    agent: &str,
) -> Result<bool, ServiceError> {
    let deleted = sqlx::query(
        "DELETE FROM agent_permission_modes WHERE workspace_id = $1 AND agent_principal_id = $2",
    )
    .bind(workspace)
    .bind(agent)
    .execute(pool)
    .await?;
    Ok(deleted.rows_affected() > 0)
}
