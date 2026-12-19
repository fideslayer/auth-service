use crate::authorization::{
    grant_rules::PermissionsMode,
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    stored_grant::{AgentMode, NewGrant, PrincipalKind},
};
use crate::error::ServiceError;
use crate::workspaces::InMemoryWorkspaceRepository;
use crate::workspaces::{GrantRepository, WorkspaceMembership, WorkspaceRepository, WorkspaceRole};

fn view_runs() -> Grant {
    Grant {
        action: GrantAction::View,
        resource: GrantResource::Runs,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }
}

pub(super) fn new(kind: PrincipalKind, principal: &str) -> NewGrant {
    NewGrant {
        kind,
        principal_id: principal.into(),
        grant: view_runs(),
        created_by: "owner".into(),
    }
}

pub(super) fn agent_mode(mode: PermissionsMode) -> AgentMode {
    AgentMode {
        agent_principal_id: "agent".into(),
        person_user_id: "maya".into(),
        mode,
    }
}

pub(super) fn repository() -> InMemoryWorkspaceRepository {
    let repository = InMemoryWorkspaceRepository::new();
    for user in ["owner", "maya"] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "w".into(),
            user_id: user.into(),
            role: WorkspaceRole::Member,
        });
    }
    repository
}

#[tokio::test]
async fn person_grant_makes_the_member_custom_and_is_read_back() {
    let repository = repository();
    let stored = repository
        .add_grant("w", new(PrincipalKind::Person, "maya"))
        .await
        .unwrap();
    let access = repository
        .get_member_access("w", "maya")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(access.mode, PermissionsMode::Custom);
    assert_eq!(access.grants, vec![view_runs()]);
    assert_eq!(
        repository.list_grants("w").await.unwrap(),
        vec![stored.clone()]
    );
    assert!(repository.delete_grant("w", &stored.id).await.unwrap());
    let access = repository
        .get_member_access("w", "maya")
        .await
        .unwrap()
        .unwrap();
    // The last row gone leaves the member custom with no rows: no access, never full.
    assert_eq!(access.mode, PermissionsMode::Custom);
    assert!(access.grants.is_empty());
    assert!(!repository.delete_grant("w", &stored.id).await.unwrap());
}

#[tokio::test]
async fn person_grant_for_a_non_member_is_not_found_and_duplicates_conflict() {
    let repository = repository();
    let missing = repository
        .add_grant("w", new(PrincipalKind::Person, "ghost"))
        .await;
    assert!(matches!(missing, Err(ServiceError::NotFound)));
    repository
        .add_grant("w", new(PrincipalKind::Key, "key"))
        .await
        .unwrap();
    let again = repository
        .add_grant("w", new(PrincipalKind::Key, "key"))
        .await;
    assert!(matches!(again, Err(ServiceError::Conflict(_))));
    assert_eq!(
        repository.get_key_grants("w", "key").await.unwrap().len(),
        1
    );
}
