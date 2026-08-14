use chrono::{DateTime, Utc};
use sqlx::FromRow;

use super::super::PostgresWorkspaceRepository;
use crate::{
    error::ServiceError,
    workspaces::{
        CreateWorkspaceInvitationInput, WorkspaceInvitation, WorkspaceInvitationStatus,
        WorkspaceRole,
    },
};

#[derive(FromRow)]
pub(super) struct Row {
    id: uuid::Uuid,
    workspace_id: String,
    email: String,
    role: String,
    status: String,
    created_by: String,
    accepted_by: Option<String>,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}
pub(super) fn invitation(row: Row) -> WorkspaceInvitation {
    WorkspaceInvitation {
        id: row.id.to_string(),
        workspace_id: row.workspace_id,
        email: row.email,
        role: if row.role == "owner" {
            WorkspaceRole::Owner
        } else {
            WorkspaceRole::Member
        },
        status: match row.status.as_str() {
            "accepting" => WorkspaceInvitationStatus::Accepting,
            "accepted" => WorkspaceInvitationStatus::Accepted,
            "revoked" => WorkspaceInvitationStatus::Revoked,
            "expired" => WorkspaceInvitationStatus::Expired,
            _ => WorkspaceInvitationStatus::Pending,
        },
        created_by: row.created_by,
        accepted_by: row.accepted_by,
        expires_at: row.expires_at,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}
pub(super) const COLUMNS: &str = "id, workspace_id, email, role, status, created_by, accepted_by, expires_at, created_at, updated_at";
pub(super) async fn create(
    repo: &PostgresWorkspaceRepository,
    input: CreateWorkspaceInvitationInput,
) -> Result<WorkspaceInvitation, ServiceError> {
    let query = format!("INSERT INTO workspace_invitations (id,workspace_id,email,role,created_by,expires_at) VALUES ($1,$2,$3,$4,$5,$6) RETURNING {COLUMNS}");
    sqlx::query_as::<_, Row>(&query)
        .bind(uuid::Uuid::new_v4())
        .bind(input.workspace_id)
        .bind(input.email)
        .bind(input.role.as_str())
        .bind(input.created_by)
        .bind(input.expires_at)
        .fetch_one(&repo.pool)
        .await
        .map(invitation)
        .map_err(Into::into)
}
pub(super) async fn list(
    repo: &PostgresWorkspaceRepository,
    workspace_id: &str,
) -> Result<Vec<WorkspaceInvitation>, ServiceError> {
    sqlx::query("UPDATE workspace_invitations SET status='expired', updated_at=NOW() WHERE status='pending' AND expires_at <= NOW()").execute(&repo.pool).await?;
    let query = format!("SELECT {COLUMNS} FROM workspace_invitations WHERE workspace_id=$1 ORDER BY created_at DESC");
    sqlx::query_as::<_, Row>(&query)
        .bind(workspace_id)
        .fetch_all(&repo.pool)
        .await
        .map(|rows| rows.into_iter().map(invitation).collect())
        .map_err(Into::into)
}
pub(super) async fn revoke(
    repo: &PostgresWorkspaceRepository,
    workspace_id: &str,
    id: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    let id = uuid::Uuid::parse_str(id).map_err(|_| ServiceError::NotFound)?;
    let query = format!("UPDATE workspace_invitations SET status='revoked',updated_at=NOW() WHERE id=$1 AND workspace_id=$2 AND status='pending' RETURNING {COLUMNS}");
    sqlx::query_as::<_, Row>(&query)
        .bind(id)
        .bind(workspace_id)
        .fetch_optional(&repo.pool)
        .await
        .map(|row| row.map(invitation))
        .map_err(Into::into)
}
