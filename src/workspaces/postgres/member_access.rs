use sqlx::PgPool;

use crate::{
    authorization::{
        grant_rules::{AgentAccess, MemberAccess, PermissionsMode},
        grants::{Grant, GrantAction, GrantResource, SystemScope},
        resource::Environment,
    },
    error::ServiceError,
};

#[derive(sqlx::FromRow)]
pub(in crate::workspaces) struct GrantRow {
    pub(in crate::workspaces) action: String,
    pub(in crate::workspaces) resource_type: String,
    pub(in crate::workspaces) systems: serde_json::Value,
    pub(in crate::workspaces) environments: serde_json::Value,
}

/// Reads a membership's mode and its person grant rows in one transaction.
/// A missing membership is None, which the caller denies. It is never `DefaultFull`.
pub(super) async fn get_member_access(
    pool: &PgPool,
    workspace: &str,
    user: &str,
) -> Result<Option<MemberAccess>, ServiceError> {
    let mut tx = pool.begin().await?;
    let mode: Option<String> = sqlx::query_scalar(
        "SELECT permissions_mode FROM workspace_memberships WHERE workspace_id = $1 AND user_id = $2",
    )
    .bind(workspace)
    .bind(user)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(mode) = mode else {
        return Ok(None);
    };
    let mode = mode_from_db(&mode)?;
    let rows = sqlx::query_as::<_, GrantRow>(
        "SELECT action, resource_type, systems, environments FROM workspace_grants \
         WHERE workspace_id = $1 AND principal_kind = 'person' AND principal_id = $2",
    )
    .bind(workspace)
    .bind(user)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let grants = rows
        .into_iter()
        .map(grant_from_row)
        .collect::<Result<_, _>>()?;
    Ok(Some(MemberAccess { mode, grants }))
}

/// Counts the memberships of a workspace.
pub(super) async fn count_memberships(
    pool: &PgPool,
    workspace: &str,
) -> Result<usize, ServiceError> {
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM workspace_memberships WHERE workspace_id = $1")
            .bind(workspace)
            .fetch_one(pool)
            .await?;
    Ok(usize::try_from(count).unwrap_or(0))
}

/// Reads the stored mode. An unknown value fails the request.
pub(super) fn mode_from_db(value: &str) -> Result<PermissionsMode, ServiceError> {
    match value {
        "default_full" => Ok(PermissionsMode::DefaultFull),
        "custom" => Ok(PermissionsMode::Custom),
        other => Err(ServiceError::Configuration(format!(
            "unknown permissions_mode {other}"
        ))),
    }
}

/// Converts a stored row. A row that does not read fails the request: a grant
/// that is silently dropped would widen access.
pub(in crate::workspaces) fn grant_from_row(row: GrantRow) -> Result<Grant, ServiceError> {
    let bad = |field: &str| ServiceError::Configuration(format!("invalid workspace grant {field}"));
    let action = match row.action.as_str() {
        "view" => GrantAction::View,
        "create" => GrantAction::Create,
        "edit" => GrantAction::Edit,
        "delete" => GrantAction::Delete,
        "approve" => GrantAction::Approve,
        _ => return Err(bad("action")),
    };
    let resource = GrantResource::from_resource_type(&row.resource_type)
        .ok_or_else(|| bad("resource_type"))?;
    let systems = if row.systems == serde_json::json!("*") {
        SystemScope::All
    } else {
        SystemScope::Only(serde_json::from_value(row.systems).map_err(|_| bad("systems"))?)
    };
    let environments: Vec<Environment> =
        serde_json::from_value(row.environments).map_err(|_| bad("environments"))?;
    Ok(Grant {
        action,
        resource,
        systems,
        environments,
    })
}

/// Reads the stored agent row. Its person comes only from this row.
pub(super) async fn get_agent_access(
    pool: &PgPool,
    workspace: &str,
    agent: &str,
) -> Result<Option<AgentAccess>, ServiceError> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT person_user_id, mode FROM agent_permission_modes \
         WHERE workspace_id = $1 AND agent_principal_id = $2",
    )
    .bind(workspace)
    .bind(agent)
    .fetch_optional(pool)
    .await?;
    row.map(|(person_user_id, mode)| {
        let mode = match mode.as_str() {
            "default" => PermissionsMode::DefaultFull,
            "custom" => PermissionsMode::Custom,
            other => {
                return Err(ServiceError::Configuration(format!(
                    "unknown agent mode {other}"
                )))
            }
        };
        Ok(AgentAccess {
            person_user_id,
            mode,
        })
    })
    .transpose()
}

#[cfg(test)]
#[path = "member_access_tests.rs"]
mod tests;
