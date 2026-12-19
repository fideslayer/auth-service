use super::InMemoryWorkspaceRepository;
use crate::authorization::{
    grant_rules::PermissionsMode,
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    stored_grant::{AgentMode, NewGrant, PrincipalKind},
};
use crate::error::ServiceError;
use crate::workspaces::{WorkspaceMembership, WorkspaceRepository, WorkspaceRole};

fn view_runs() -> Grant {
    Grant {
        action: GrantAction::View,
        resource: GrantResource::Runs,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }
}

fn new(kind: PrincipalKind, principal: &str) -> NewGrant {
    NewGrant {
        kind,
        principal_id: principal.into(),
        grant: view_runs(),
        created_by: "owner".into(),
    }
}

fn agent_mode(mode: PermissionsMode) -> AgentMode {
    AgentMode {
        agent_principal_id: "agent".into(),
        person_user_id: "maya".into(),
        mode,
    }
}

fn repository() -> InMemoryWorkspaceRepository {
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
    let stored = repository.add_grant("w", new(PrincipalKind::Person, "maya")).await.unwrap();
    let access = repository.get_member_access("w", "maya").await.unwrap().unwrap();
    assert_eq!(access.mode, PermissionsMode::Custom);
    assert_eq!(access.grants, vec![view_runs()]);
    assert_eq!(repository.list_grants("w").await.unwrap(), vec![stored.clone()]);
    assert!(repository.delete_grant("w", &stored.id).await.unwrap());
    let access = repository.get_member_access("w", "maya").await.unwrap().unwrap();
    // The last row gone leaves the member custom with no rows: no access, never full.
    assert_eq!(access.mode, PermissionsMode::Custom);
    assert!(access.grants.is_empty());
    assert!(!repository.delete_grant("w", &stored.id).await.unwrap());
}

#[tokio::test]
async fn person_grant_for_a_non_member_is_not_found_and_duplicates_conflict() {
    let repository = repository();
    let missing = repository.add_grant("w", new(PrincipalKind::Person, "ghost")).await;
    assert!(matches!(missing, Err(ServiceError::NotFound)));
    repository.add_grant("w", new(PrincipalKind::Key, "key")).await.unwrap();
    let again = repository.add_grant("w", new(PrincipalKind::Key, "key")).await;
    assert!(matches!(again, Err(ServiceError::Conflict(_))));
    assert_eq!(repository.get_key_grants("w", "key").await.unwrap().len(), 1);
}

#[tokio::test]
async fn agent_grant_needs_custom_mode_and_default_mode_drops_the_rows() {
    let repository = repository();
    let early = repository.add_grant("w", new(PrincipalKind::Agent, "agent")).await;
    assert!(matches!(early, Err(ServiceError::Conflict(_))));
    repository.put_agent_mode("w", agent_mode(PermissionsMode::Custom)).await.unwrap();
    repository.add_grant("w", new(PrincipalKind::Agent, "agent")).await.unwrap();
    assert_eq!(repository.get_agent_grants("w", "agent").await.unwrap().len(), 1);
    repository.put_agent_mode("w", agent_mode(PermissionsMode::DefaultFull)).await.unwrap();
    assert!(repository.get_agent_grants("w", "agent").await.unwrap().is_empty());
    assert_eq!(repository.list_agent_modes("w").await.unwrap().len(), 1);
}

#[tokio::test]
async fn agent_mode_needs_a_member_person_and_a_non_member_agent_id() {
    let repository = repository();
    let mut ghost = agent_mode(PermissionsMode::Custom);
    ghost.person_user_id = "ghost".into();
    assert!(matches!(repository.put_agent_mode("w", ghost).await, Err(ServiceError::NotFound)));
    let mut clash = agent_mode(PermissionsMode::Custom);
    clash.agent_principal_id = "owner".into();
    assert!(matches!(repository.put_agent_mode("w", clash).await, Err(ServiceError::Conflict(_))));
}

#[tokio::test]
async fn removing_the_person_removes_the_agent_and_its_rows_like_the_database_cascade() {
    let repository = repository();
    repository.put_agent_mode("w", agent_mode(PermissionsMode::Custom)).await.unwrap();
    repository.add_grant("w", new(PrincipalKind::Agent, "agent")).await.unwrap();
    repository.add_grant("w", new(PrincipalKind::Key, "key")).await.unwrap();
    repository.delete_membership("w", "maya").await.unwrap();
    assert!(repository.get_agent_access("w", "agent").await.unwrap().is_none());
    assert!(repository.get_agent_grants("w", "agent").await.unwrap().is_empty());
    assert_eq!(repository.get_key_grants("w", "key").await.unwrap().len(), 1);
    assert!(!repository.delete_agent_mode("w", "agent").await.unwrap());
}
