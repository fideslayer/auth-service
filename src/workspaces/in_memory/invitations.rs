use chrono::Utc;
use uuid::Uuid;

use crate::{
    error::ServiceError,
    workspaces::{CreateWorkspaceInvitationInput, WorkspaceInvitation, WorkspaceInvitationStatus},
};

use super::InMemoryWorkspaceRepository;

pub(super) async fn create(
    repository: &InMemoryWorkspaceRepository,
    input: CreateWorkspaceInvitationInput,
) -> Result<WorkspaceInvitation, ServiceError> {
    let now = Utc::now();
    let invitation = WorkspaceInvitation {
        id: Uuid::new_v4().to_string(),
        workspace_id: input.workspace_id,
        email: input.email,
        role: input.role,
        status: WorkspaceInvitationStatus::Pending,
        created_by: input.created_by,
        accepted_by: None,
        expires_at: input.expires_at,
        created_at: now,
        updated_at: now,
    };
    repository
        .state
        .write()
        .expect("workspace state write lock")
        .invitations
        .insert(invitation.id.clone(), invitation.clone());
    Ok(invitation)
}
pub(super) async fn list(
    repository: &InMemoryWorkspaceRepository,
    workspace_id: &str,
) -> Result<Vec<WorkspaceInvitation>, ServiceError> {
    let now = Utc::now();
    let mut state = repository
        .state
        .write()
        .expect("workspace state write lock");
    for invitation in state.invitations.values_mut() {
        if invitation.status == WorkspaceInvitationStatus::Pending && invitation.expires_at <= now {
            invitation.status = WorkspaceInvitationStatus::Expired;
            invitation.updated_at = now;
        }
    }
    Ok(state
        .invitations
        .values()
        .filter(|value| value.workspace_id == workspace_id)
        .cloned()
        .collect())
}
pub(super) async fn revoke(
    repository: &InMemoryWorkspaceRepository,
    workspace_id: &str,
    id: &str,
) -> Result<Option<WorkspaceInvitation>, ServiceError> {
    let mut state = repository
        .state
        .write()
        .expect("workspace state write lock");
    let Some(value) = state.invitations.get_mut(id) else {
        return Ok(None);
    };
    if value.workspace_id != workspace_id {
        return Ok(None);
    }
    if value.status == WorkspaceInvitationStatus::Pending {
        value.status = WorkspaceInvitationStatus::Revoked;
        value.updated_at = Utc::now();
    }
    Ok(Some(value.clone()))
}
pub(super) async fn pending(
    repository: &InMemoryWorkspaceRepository,
    id: &str,
    email: &str,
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
    Ok(
        (value.status == WorkspaceInvitationStatus::Pending && value.email == email)
            .then(|| value.clone()),
    )
}
pub(super) async fn accept(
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
    if value.status != WorkspaceInvitationStatus::Pending
        || value.expires_at <= now
        || value.email != email
    {
        if value.status == WorkspaceInvitationStatus::Pending && value.expires_at <= now {
            value.status = WorkspaceInvitationStatus::Expired;
            value.updated_at = now;
        }
        return Ok(None);
    }
    value.status = WorkspaceInvitationStatus::Accepted;
    value.accepted_by = Some(user.into());
    value.updated_at = now;
    Ok(Some(value.clone()))
}
