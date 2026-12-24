use jiff::{SignedDuration, Timestamp};

use crate::workspaces::invitations::invitation_expiry;
use crate::workspaces::{
    InMemoryWorkspaceRepository, Workspace, WorkspaceInvitation, WorkspaceRepository, WorkspaceRole,
};

fn repository() -> InMemoryWorkspaceRepository {
    let repo = InMemoryWorkspaceRepository::new();
    let now = Timestamp::now();
    repo.seed_workspace(Workspace {
        id: "w".into(),
        name: "w".into(),
        created_by: "owner".into(),
        registry_url: None,
        archived_at: None,
        created_at: now,
        updated_at: now,
    });
    repo
}

fn invitation(expires_at: Timestamp) -> WorkspaceInvitation {
    WorkspaceInvitation {
        workspace_id: "w".into(),
        email: "a@example.com".into(),
        role: WorkspaceRole::Member,
        invited_by: "owner".into(),
        expires_at,
    }
}

#[test]
fn an_invitation_expires_seven_days_after_it_is_made() {
    let now = Timestamp::now();
    assert_eq!(
        invitation_expiry(now).duration_since(now),
        SignedDuration::from_hours(168)
    );
}

#[tokio::test]
async fn an_unexpired_invitation_is_claimed() {
    let repo = repository();
    let future = invitation_expiry(Timestamp::now());
    repo.upsert_invitation(invitation(future)).await.unwrap();

    let claimed = repo.claim_invitations("a@example.com", "u").await.unwrap();

    assert_eq!(claimed, vec!["w".to_string()]);
}

// Release 1 stores no state and enforces no expiry, so an invitation past its
// `expires_at` is still claimed. Release 2 changes this together with the schema.
#[tokio::test]
async fn an_expired_invitation_is_still_claimed_in_this_release() {
    let repo = repository();
    let past = Timestamp::now() - SignedDuration::from_secs(1);
    repo.upsert_invitation(invitation(past)).await.unwrap();

    let claimed = repo.claim_invitations("a@example.com", "u").await.unwrap();

    assert_eq!(claimed, vec!["w".to_string()]);
}
