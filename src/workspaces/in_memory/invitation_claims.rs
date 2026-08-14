use chrono::Utc;

use crate::{
    error::ServiceError,
    workspaces::{WorkspaceInvitation, WorkspaceInvitationStatus},
};

use super::InMemoryWorkspaceRepository;

pub(super) async fn claim(
    repository: &InMemoryWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    let now = Utc::now();
    let mut state = repository
        .state
        .write()
        .expect("workspace state write lock");
    let Some(value) = state.invitations.get_mut(id) else {
        return Ok(None);
    };
    if value.status == WorkspaceInvitationStatus::Pending && value.expires_at <= now {
        value.status = WorkspaceInvitationStatus::Expired;
        value.updated_at = now;
    }
    if value.status != WorkspaceInvitationStatus::Pending || value.email != email {
        return Ok(None);
    }
    value.status = WorkspaceInvitationStatus::Accepting;
    value.accepted_by = Some(user.into());
    value.updated_at = now;
    Ok(Some(value.clone()))
}

pub(super) async fn release_claim(
    repository: &InMemoryWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    update_claim(
        repository,
        id,
        email,
        user,
        WorkspaceInvitationStatus::Pending,
    )
    .await
}

pub(super) async fn complete_claim(
    repository: &InMemoryWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    update_claim(
        repository,
        id,
        email,
        user,
        WorkspaceInvitationStatus::Accepted,
    )
    .await
}

async fn update_claim(
    repository: &InMemoryWorkspaceRepository,
    id: &str,
    email: &str,
    user: &str,
    status: WorkspaceInvitationStatus,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    let mut state = repository
        .state
        .write()
        .expect("workspace state write lock");
    let Some(value) = state.invitations.get_mut(id) else {
        return Ok(None);
    };
    if value.status != WorkspaceInvitationStatus::Accepting
        || value.email != email
        || value.accepted_by.as_deref() != Some(user)
    {
        return Ok(None);
    }
    value.status = status;
    if status == WorkspaceInvitationStatus::Pending {
        value.accepted_by = None;
    }
    value.updated_at = Utc::now();
    Ok(Some(value.clone()))
}
