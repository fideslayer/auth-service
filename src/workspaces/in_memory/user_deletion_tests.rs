use crate::workspaces::{
    InMemoryWorkspaceRepository, SoleOwnedWorkspace, Workspace, WorkspaceInvitation,
    WorkspaceMembership, WorkspaceRepository, WorkspaceRole,
};

const USER: &str = "auth0|integration";

fn workspace(id: &str) -> Workspace {
    let now = jiff::Timestamp::now();
    Workspace {
        id: id.into(),
        name: id.into(),
        created_by: USER.into(),
        registry_url: None,
        archived_at: None,
        created_at: now,
        updated_at: now,
    }
}

fn membership(workspace: &str, user: &str, role: WorkspaceRole) -> WorkspaceMembership {
    WorkspaceMembership {
        workspace_id: workspace.into(),
        user_id: user.into(),
        role,
    }
}

#[tokio::test]
async fn deletes_sole_owned_workspaces_and_keeps_shared_ones() {
    let repo = InMemoryWorkspaceRepository::new();
    for id in ["solo", "shared"] {
        repo.seed_workspace(workspace(id));
    }
    repo.seed_membership(membership("solo", USER, WorkspaceRole::Owner));
    repo.seed_membership(membership("solo", "auth0|member", WorkspaceRole::Member));
    repo.seed_membership(membership("shared", USER, WorkspaceRole::Owner));
    repo.seed_membership(membership("shared", "auth0|co_owner", WorkspaceRole::Owner));
    repo.seed_membership(membership("shared", "auth0|member", WorkspaceRole::Member));

    let deleted = repo.delete_user(USER).await.unwrap();

    assert_eq!(deleted, vec!["solo".to_string()]);
    assert!(repo.get_workspace("solo").await.unwrap().is_none());
    assert!(repo.get_workspace("shared").await.unwrap().is_some());
    assert!(repo
        .get_membership("solo", "auth0|member")
        .await
        .unwrap()
        .is_none());
    assert!(repo.get_membership("shared", USER).await.unwrap().is_none());
    assert!(repo
        .get_membership("shared", "auth0|co_owner")
        .await
        .unwrap()
        .is_some());
}

#[tokio::test]
async fn deletes_the_default_workspace_link_and_sent_invitations() {
    let repo = InMemoryWorkspaceRepository::new();
    for id in ["solo", "shared"] {
        repo.seed_workspace(workspace(id));
    }
    repo.seed_membership(membership("solo", USER, WorkspaceRole::Owner));
    repo.seed_membership(membership("shared", USER, WorkspaceRole::Member));
    repo.seed_membership(membership("shared", "auth0|owner", WorkspaceRole::Owner));
    for (workspace_id, invited_by) in [("shared", USER), ("shared", "auth0|owner")] {
        let email = format!("{invited_by}@example.com");
        let invitation = WorkspaceInvitation {
            workspace_id: workspace_id.into(),
            email,
            role: WorkspaceRole::Member,
            invited_by: invited_by.into(),
            expires_at: crate::workspaces::invitations::invitation_expiry(jiff::Timestamp::now()),
        };
        repo.upsert_invitation(invitation).await.unwrap();
    }

    repo.delete_user(USER).await.unwrap();

    assert!(repo.get_default_workspace(USER).await.unwrap().is_none());
    // Only the invitation sent by the owner who stays is left.
    assert!(repo
        .claim_invitations(&format!("{USER}@example.com"), "x")
        .await
        .unwrap()
        .is_empty());
    let kept = repo
        .claim_invitations("auth0|owner@example.com", "auth0|new")
        .await
        .unwrap();
    assert_eq!(kept, vec!["shared".to_string()]);
}

#[tokio::test]
async fn lists_sole_owned_workspaces_with_their_registry_url_and_changes_nothing() {
    let repo = InMemoryWorkspaceRepository::new();
    let mut own_registry = workspace("custom");
    own_registry.registry_url = Some("https://registry.customer.example".into());
    for ws in [workspace("solo"), own_registry, workspace("shared")] {
        repo.seed_workspace(ws);
    }
    repo.seed_membership(membership("solo", USER, WorkspaceRole::Owner));
    repo.seed_membership(membership("custom", USER, WorkspaceRole::Owner));
    repo.seed_membership(membership("shared", USER, WorkspaceRole::Owner));
    repo.seed_membership(membership("shared", "auth0|co_owner", WorkspaceRole::Owner));

    let owned = repo.sole_owned_workspaces(USER).await.unwrap();

    assert_eq!(
        owned,
        vec![
            SoleOwnedWorkspace {
                id: "custom".into(),
                registry_url: Some("https://registry.customer.example".into()),
            },
            SoleOwnedWorkspace {
                id: "solo".into(),
                registry_url: None,
            },
        ]
    );
    assert!(repo.get_workspace("solo").await.unwrap().is_some());
    assert!(repo.get_membership("solo", USER).await.unwrap().is_some());
}
