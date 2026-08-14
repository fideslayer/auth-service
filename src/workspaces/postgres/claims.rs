use super::{
    invitations::{invitation, Row, COLUMNS},
    PostgresWorkspaceRepository,
};
use crate::{error::ServiceError, workspaces::WorkspaceInvitation};

pub(super) async fn claim(
    repo: &PostgresWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    update(repo, id, email, user, "accepting", false).await
}

pub(super) async fn release(
    repo: &PostgresWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    update(repo, id, email, user, "pending", true).await
}

pub(super) async fn complete(
    repo: &PostgresWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    update(repo, id, email, user, "accepted", false).await
}

async fn update(
    repo: &PostgresWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
    status: &str,
    clear_claimant: bool,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    let id = uuid::Uuid::parse_str(id).map_err(|_| ServiceError::NotFound)?;
    let query = format!(
        "UPDATE workspace_invitations SET status=$4,accepted_by=CASE WHEN $5 THEN NULL ELSE $3 END,updated_at=NOW() WHERE id=$1 AND email=$2 AND status='accepting' AND accepted_by=$3 RETURNING {COLUMNS}"
    );
    if status == "accepting" {
        let query = format!(
            "UPDATE workspace_invitations SET status='accepting',accepted_by=$3,updated_at=NOW() WHERE id=$1 AND email=$2 AND status='pending' AND expires_at > NOW() RETURNING {COLUMNS}"
        );
        return sqlx::query_as::<_, Row>(&query)
            .bind(id)
            .bind(email)
            .bind(user)
            .fetch_optional(&repo.pool)
            .await
            .map(|row| row.map(invitation))
            .map_err(Into::into);
    }
    sqlx::query_as::<_, Row>(&query)
        .bind(id)
        .bind(email)
        .bind(user)
        .bind(status)
        .bind(clear_claimant)
        .fetch_optional(&repo.pool)
        .await
        .map(|row| row.map(invitation))
        .map_err(Into::into)
}
