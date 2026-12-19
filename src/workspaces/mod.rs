pub(crate) mod ensure_workspace_membership;
mod grants;
pub(crate) mod invitations;
mod models;
mod postgres;
mod repository;

#[cfg(test)]
mod in_memory;

pub use grants::GrantRepository;
#[cfg(test)]
pub use in_memory::InMemoryWorkspaceRepository;
pub use models::{
    CreateWorkspaceInput, ProvisionedWorkspace, SoleOwnedWorkspace, UpdateWorkspaceInput,
    Workspace, WorkspaceInvitation, WorkspaceMembership, WorkspaceRole,
};
pub use postgres::PostgresWorkspaceRepository;
pub use repository::{DynWorkspaceRepository, WorkspaceRepository};

#[cfg(test)]
#[path = "access_tests.rs"]
mod access_tests;

#[cfg(test)]
mod membership_tests {
    use super::*;

    #[tokio::test]
    async fn workspace_creation_persists_an_owner_membership() {
        let repository = InMemoryWorkspaceRepository::new();
        let workspace = repository
            .create_workspace(CreateWorkspaceInput {
                name: "Test workspace".into(),
                created_by: "user-1".into(),
            })
            .await
            .expect("workspace");
        let membership = repository
            .get_membership(&workspace.id, "user-1")
            .await
            .expect("membership")
            .expect("owner membership");
        assert_eq!(membership.role, WorkspaceRole::Owner);
    }

    #[tokio::test]
    async fn agent_mode_and_person_are_read_from_the_stored_agent_row() {
        use crate::authorization::grant_rules::{AgentAccess, PermissionsMode};
        let repository = InMemoryWorkspaceRepository::new();
        repository.seed_agent_access(
            "workspace_1",
            "agent_1",
            AgentAccess {
                person_user_id: "maya".into(),
                mode: PermissionsMode::Custom,
            },
        );
        let access = repository
            .get_agent_access("workspace_1", "agent_1")
            .await
            .expect("read")
            .expect("stored agent row");
        assert_eq!(access.person_user_id, "maya");
        assert_eq!(access.mode, PermissionsMode::Custom);
        assert!(repository
            .get_agent_access("workspace_1", "unknown")
            .await
            .expect("read")
            .is_none());
    }

    #[tokio::test]
    async fn agent_and_key_rows_are_read_by_principal_kind_and_workspace() {
        use crate::authorization::grants::{
            Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS,
        };
        let row = Grant {
            action: GrantAction::View,
            resource: GrantResource::Runs,
            systems: SystemScope::All,
            environments: ALL_ENVIRONMENTS.to_vec(),
        };
        let repository = InMemoryWorkspaceRepository::new();
        repository.seed_agent_grants("workspace_1", "agent_1", vec![row.clone()]);
        repository.seed_key_grants("workspace_1", "key_1", vec![row.clone()]);

        let agent = repository.get_agent_grants("workspace_1", "agent_1").await;
        assert_eq!(agent.expect("read"), vec![row.clone()]);
        let key = repository.get_key_grants("workspace_1", "key_1").await;
        assert_eq!(key.expect("read"), vec![row]);
        // Kinds do not mix, and another workspace or principal has no rows.
        for (workspace, principal) in [("workspace_1", "key_1"), ("other", "agent_1")] {
            let rows = repository.get_agent_grants(workspace, principal).await;
            assert!(rows.expect("read").is_empty());
        }
        let rows = repository.get_key_grants("workspace_1", "agent_1").await;
        assert!(rows.expect("read").is_empty());
    }

    #[tokio::test]
    async fn membership_updates_change_relational_authorization_role() {
        let repository = InMemoryWorkspaceRepository::new();
        let workspace = repository
            .create_workspace(CreateWorkspaceInput {
                name: "Test workspace".into(),
                created_by: "owner".into(),
            })
            .await
            .expect("workspace");
        repository
            .upsert_membership(WorkspaceMembership {
                workspace_id: workspace.id.clone(),
                user_id: "member".into(),
                role: WorkspaceRole::Member,
            })
            .await
            .expect("membership");
        repository
            .update_membership(&workspace.id, "member", WorkspaceRole::Owner)
            .await
            .expect("update")
            .expect("existing membership");
        assert_eq!(
            repository
                .get_membership(&workspace.id, "member")
                .await
                .expect("membership")
                .expect("membership")
                .role,
            WorkspaceRole::Owner
        );
    }
}
