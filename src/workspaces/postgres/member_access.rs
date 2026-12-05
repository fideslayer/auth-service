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
struct GrantRow {
    action: String,
    resource_type: String,
    systems: serde_json::Value,
    environments: serde_json::Value,
}

/// Loads one membership's mode and its person grant rows. A missing membership
/// reads as DefaultFull, and the caller checks the membership first.
pub(super) async fn get_member_access(
    pool: &PgPool,
    workspace: &str,
    user: &str,
) -> Result<MemberAccess, ServiceError> {
    let mode: Option<String> = sqlx::query_scalar(
        "SELECT permissions_mode FROM workspace_memberships WHERE workspace_id = $1 AND user_id = $2",
    )
    .bind(workspace)
    .bind(user)
    .fetch_optional(pool)
    .await?;
    let rows = sqlx::query_as::<_, GrantRow>(
        "SELECT action, resource_type, systems, environments FROM workspace_grants \
         WHERE workspace_id = $1 AND principal_kind = 'person' AND principal_id = $2",
    )
    .bind(workspace)
    .bind(user)
    .fetch_all(pool)
    .await?;
    let mode = match mode.as_deref() {
        None | Some("default_full") => PermissionsMode::DefaultFull,
        Some("custom") => PermissionsMode::Custom,
        Some(other) => {
            return Err(ServiceError::Configuration(format!(
                "unknown permissions_mode {other}"
            )))
        }
    };
    let grants: Vec<Grant> = rows
        .into_iter()
        .map(grant_from_row)
        .collect::<Result<_, _>>()?;
    Ok(MemberAccess { mode, grants })
}

/// Converts a stored row. A row that does not read fails the request: a grant
/// that is silently dropped would widen access.
fn grant_from_row(row: GrantRow) -> Result<Grant, ServiceError> {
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
