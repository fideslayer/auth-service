use super::*;

#[tokio::test]
async fn missing_membership_has_no_member_access() {
    let repository = InMemoryWorkspaceRepository::new();

    assert!(repository
        .get_member_access("workspace_1", "nobody")
        .await
        .expect("read")
        .is_none());
}

#[tokio::test]
async fn stored_custom_member_mode_is_read_back() {
    use crate::authorization::grant_rules::{MemberAccess, PermissionsMode};
    let repository = InMemoryWorkspaceRepository::new();
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: "maya".into(),
        role: WorkspaceRole::Member,
    });
    repository.seed_member_access(
        "workspace_1",
        "maya",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: Vec::new(),
        },
    );

    let access = repository
        .get_member_access("workspace_1", "maya")
        .await
        .expect("read")
        .expect("membership");
    assert_eq!(access.mode, PermissionsMode::Custom);
}

#[tokio::test]
async fn member_without_stored_mode_reads_as_default_full() {
    use crate::authorization::grant_rules::PermissionsMode;
    let repository = InMemoryWorkspaceRepository::new();
    repository.seed_membership(WorkspaceMembership {
        workspace_id: "workspace_1".into(),
        user_id: "sam".into(),
        role: WorkspaceRole::Member,
    });

    let access = repository
        .get_member_access("workspace_1", "sam")
        .await
        .expect("read")
        .expect("membership");
    assert_eq!(access.mode, PermissionsMode::DefaultFull);
    assert_eq!(
        repository
            .count_memberships("workspace_1")
            .await
            .expect("count"),
        1
    );
}
