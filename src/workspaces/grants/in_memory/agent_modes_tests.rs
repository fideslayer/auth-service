use super::grant_writes_tests::{agent_mode, new, repository};
use crate::authorization::{grant_rules::PermissionsMode, stored_grant::PrincipalKind};
use crate::error::ServiceError;
use crate::workspaces::{GrantRepository, WorkspaceRepository};

#[tokio::test]
async fn agent_grant_needs_custom_mode_and_default_mode_drops_the_rows() {
    let repository = repository();
    let early = repository
        .add_grant("w", new(PrincipalKind::Agent, "agent"))
        .await;
    assert!(matches!(early, Err(ServiceError::Conflict(_))));
    repository
        .put_agent_mode("w", agent_mode(PermissionsMode::Custom))
        .await
        .unwrap();
    repository
        .add_grant("w", new(PrincipalKind::Agent, "agent"))
        .await
        .unwrap();
    assert_eq!(
        repository
            .get_agent_grants("w", "agent")
            .await
            .unwrap()
            .len(),
        1
    );
    repository
        .put_agent_mode("w", agent_mode(PermissionsMode::DefaultFull))
        .await
        .unwrap();
    assert!(repository
        .get_agent_grants("w", "agent")
        .await
        .unwrap()
        .is_empty());
    assert_eq!(repository.list_agent_modes("w").await.unwrap().len(), 1);
}

#[tokio::test]
async fn agent_mode_needs_a_member_person_and_a_non_member_agent_id() {
    let repository = repository();
    let mut ghost = agent_mode(PermissionsMode::Custom);
    ghost.person_user_id = "ghost".into();
    assert!(matches!(
        repository.put_agent_mode("w", ghost).await,
        Err(ServiceError::NotFound)
    ));
    let mut clash = agent_mode(PermissionsMode::Custom);
    clash.agent_principal_id = "owner".into();
    assert!(matches!(
        repository.put_agent_mode("w", clash).await,
        Err(ServiceError::Conflict(_))
    ));
}

#[tokio::test]
async fn removing_the_person_removes_the_agent_and_its_rows_like_the_database_cascade() {
    let repository = repository();
    repository
        .put_agent_mode("w", agent_mode(PermissionsMode::Custom))
        .await
        .unwrap();
    repository
        .add_grant("w", new(PrincipalKind::Agent, "agent"))
        .await
        .unwrap();
    repository
        .add_grant("w", new(PrincipalKind::Key, "key"))
        .await
        .unwrap();
    repository.delete_membership("w", "maya").await.unwrap();
    assert!(repository
        .get_agent_access("w", "agent")
        .await
        .unwrap()
        .is_none());
    assert!(repository
        .get_agent_grants("w", "agent")
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        repository.get_key_grants("w", "key").await.unwrap().len(),
        1
    );
    assert!(!repository.delete_agent_mode("w", "agent").await.unwrap());
}
