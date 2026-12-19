use serde_json::{json, Value};
use sqlx::PgPool;

use crate::workspaces::postgres::member_access::{grant_from_row, GrantRow};
use crate::{
    authorization::{
        grants::SystemScope,
        stored_grant::{
            action_name, environment_name, resource_name, NewGrant, PrincipalKind, StoredGrant,
        },
    },
    error::ServiceError,
};

type StoredRow = (String, String, String, String, String, Value, Value);

pub(super) async fn list_grants(
    pool: &PgPool,
    workspace: &str,
) -> Result<Vec<StoredGrant>, ServiceError> {
    let rows = sqlx::query_as::<_, StoredRow>(
        "SELECT id::text, principal_kind, principal_id, action, resource_type, systems, environments \
         FROM workspace_grants WHERE workspace_id = $1 ORDER BY created_at, id",
    )
    .bind(workspace)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(
            |(id, kind, principal_id, action, resource_type, systems, environments)| {
                let kind = PrincipalKind::parse(&kind).ok_or_else(|| {
                    ServiceError::Configuration("invalid workspace grant principal_kind".into())
                })?;
                let grant = grant_from_row(GrantRow {
                    action,
                    resource_type,
                    systems,
                    environments,
                })?;
                Ok(StoredGrant {
                    id,
                    kind,
                    principal_id,
                    grant,
                })
            },
        )
        .collect()
}

/// Writes one row in one transaction. A person grant sets the member `custom` first.
pub(super) async fn add_grant(
    pool: &PgPool,
    workspace: &str,
    new: NewGrant,
) -> Result<StoredGrant, ServiceError> {
    let mut tx = pool.begin().await?;
    match new.kind {
        PrincipalKind::Person => {
            let updated = sqlx::query(
                "UPDATE workspace_memberships SET permissions_mode = 'custom' \
                 WHERE workspace_id = $1 AND user_id = $2",
            )
            .bind(workspace)
            .bind(&new.principal_id)
            .execute(&mut *tx)
            .await?;
            if updated.rows_affected() == 0 {
                return Err(ServiceError::NotFound);
            }
        }
        PrincipalKind::Agent => {
            let mode: Option<String> = sqlx::query_scalar(
                "SELECT mode FROM agent_permission_modes WHERE workspace_id = $1 AND agent_principal_id = $2 FOR SHARE",
            )
            .bind(workspace)
            .bind(&new.principal_id)
            .fetch_optional(&mut *tx)
            .await?;
            if mode.as_deref() != Some("custom") {
                return Err(ServiceError::Conflict(
                    "the agent is not in custom mode".into(),
                ));
            }
        }
        PrincipalKind::Key => {}
    }
    let systems = match &new.grant.systems {
        SystemScope::All => json!("*"),
        SystemScope::Only(ids) => json!(ids),
    };
    let environments: Vec<&str> = new
        .grant
        .environments
        .iter()
        .map(|&e| environment_name(e))
        .collect();
    let member = (new.kind == PrincipalKind::Person).then_some(new.principal_id.as_str());
    let id: Option<String> = sqlx::query_scalar(
        "INSERT INTO workspace_grants (workspace_id, principal_kind, principal_id, member_user_id, \
         action, resource_type, systems, environments, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) ON CONFLICT DO NOTHING RETURNING id::text",
    )
    .bind(workspace)
    .bind(new.kind.as_str())
    .bind(&new.principal_id)
    .bind(member)
    .bind(action_name(new.grant.action))
    .bind(resource_name(new.grant.resource))
    .bind(systems)
    .bind(json!(environments))
    .bind(&new.created_by)
    .fetch_optional(&mut *tx)
    .await?;
    let id = id.ok_or_else(|| ServiceError::Conflict("the grant already exists".into()))?;
    tx.commit().await?;
    Ok(StoredGrant {
        id,
        kind: new.kind,
        principal_id: new.principal_id,
        grant: new.grant,
    })
}

pub(super) async fn delete_grant(
    pool: &PgPool,
    workspace: &str,
    id: &str,
) -> Result<bool, ServiceError> {
    let Ok(id) = uuid::Uuid::parse_str(id) else {
        return Ok(false);
    };
    let deleted =
        sqlx::query("DELETE FROM workspace_grants WHERE workspace_id = $1 AND id = $2::uuid")
            .bind(workspace)
            .bind(id.to_string())
            .execute(pool)
            .await?;
    Ok(deleted.rows_affected() > 0)
}
