use chrono::{Duration, Utc};

use super::{
    CreateWorkspaceInvitationInput, InMemoryWorkspaceRepository, WorkspaceRepository, WorkspaceRole,
};

#[tokio::test]
async fn accepts_only_a_pending_unexpired_invitation_for_the_verified_exact_email() {
    let repository = InMemoryWorkspaceRepository::new();
    let invitation = repository
        .create_invitation(CreateWorkspaceInvitationInput {
            workspace_id: "workspace_1".into(),
            email: "invitee@example.com".into(),
            role: WorkspaceRole::Member,
            created_by: "auth0|owner".into(),
            expires_at: Utc::now() + Duration::days(7),
        })
        .await
        .expect("create invitation");

    assert_eq!(
        repository
            .pending_invitation(&invitation.id, "invitee@example.com")
            .await
            .expect("load pending invitation")
            .expect("exact email sees pending invitation")
            .status,
        super::WorkspaceInvitationStatus::Pending
    );
    assert!(repository
        .accept_invitation(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("exact verified email accepts invitation")
        .is_some());
    assert!(repository
        .accept_invitation(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("accepted invitation is not accepted twice")
        .is_none());
    assert!(repository
        .accept_invitation(&invitation.id, "other@example.com", "auth0|other")
        .await
        .expect("different email is not accepted")
        .is_none());
}

#[tokio::test]
async fn cannot_revoke_an_invitation_from_another_workspace() {
    let repository = InMemoryWorkspaceRepository::new();
    let invitation = repository
        .create_invitation(CreateWorkspaceInvitationInput {
            workspace_id: "workspace_1".into(),
            email: "invitee@example.com".into(),
            role: WorkspaceRole::Member,
            created_by: "auth0|owner".into(),
            expires_at: Utc::now() + Duration::days(7),
        })
        .await
        .expect("create invitation");

    assert!(repository
        .revoke_invitation("workspace_2", &invitation.id)
        .await
        .expect("cross-workspace revoke is evaluated")
        .is_none());
    assert_eq!(
        repository
            .list_invitations("workspace_1")
            .await
            .expect("list workspace invitations")[0]
            .status,
        super::WorkspaceInvitationStatus::Pending
    );
}
