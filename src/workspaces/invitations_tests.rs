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

    let claimed = repository
        .claim_invitation(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("exact verified email claims invitation")
        .expect("exact email claims pending invitation");
    assert_eq!(claimed.status, super::WorkspaceInvitationStatus::Accepting);
    assert!(repository
        .complete_invitation_claim(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("claim completes")
        .is_some());
    assert!(repository
        .claim_invitation(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("accepted invitation is not claimed twice")
        .is_none());
    assert!(repository
        .claim_invitation(&invitation.id, "other@example.com", "auth0|other")
        .await
        .expect("different email is not accepted")
        .is_none());
}

#[tokio::test]
async fn claim_allows_only_one_acceptor_and_blocks_concurrent_revoke() {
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

    let claimed = repository
        .claim_invitation(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("claim invitation")
        .expect("first acceptor claims invitation");
    assert_eq!(claimed.status, super::WorkspaceInvitationStatus::Accepting);
    assert_eq!(claimed.accepted_by.as_deref(), Some("auth0|invitee"));
    assert!(repository
        .claim_invitation(&invitation.id, "invitee@example.com", "auth0|other")
        .await
        .expect("second accept is evaluated")
        .is_none());
    assert!(repository
        .revoke_invitation("workspace_1", &invitation.id)
        .await
        .expect("revoke is evaluated")
        .is_none());
    assert!(repository
        .complete_invitation_claim(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("complete claim")
        .is_some());
}

#[tokio::test]
async fn releases_only_the_matching_claim_back_to_pending_after_fga_failure() {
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

    repository
        .claim_invitation(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("claim invitation");
    assert!(repository
        .release_invitation_claim(&invitation.id, "invitee@example.com", "auth0|other")
        .await
        .expect("wrong claimant release is evaluated")
        .is_none());
    let released = repository
        .release_invitation_claim(&invitation.id, "invitee@example.com", "auth0|invitee")
        .await
        .expect("release matching claim")
        .expect("matching claimant releases invitation");
    assert_eq!(released.status, super::WorkspaceInvitationStatus::Pending);
    assert_eq!(released.accepted_by, None);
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
