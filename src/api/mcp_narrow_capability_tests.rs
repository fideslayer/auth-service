use super::mcp_capability_tests::principal;
use super::workspace_access_api_tests::seed_workspace;
use crate::authorization::grant_rules::{MemberAccess, PermissionsMode};
use crate::authorization::grants::{
    Grant, GrantAction, SystemScope, ALL_ENVIRONMENTS, ALL_RESOURCES,
};
use crate::workspaces::{
    DynWorkspaceRepository, InMemoryWorkspaceRepository, WorkspaceMembership, WorkspaceRole,
};
use std::sync::Arc;

#[tokio::test]
async fn mcp_capabilities_ignore_narrow_system_and_environment_rows() {
    use crate::authorization::resource::Environment;
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "shared");
    for (user, role) in [
        ("auth0|owner", WorkspaceRole::Owner),
        ("auth0|one_system", WorkspaceRole::Member),
        ("auth0|one_environment", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "shared".into(),
            user_id: user.into(),
            role,
        });
    }
    let every_type = |systems: crate::authorization::grants::SystemScope,
                      environments: Vec<Environment>| {
        [GrantAction::View, GrantAction::Create, GrantAction::Edit]
            .into_iter()
            .flat_map(move |action| {
                let (systems, environments) = (systems.clone(), environments.clone());
                ALL_RESOURCES.iter().map(move |&resource| Grant {
                    action,
                    resource,
                    systems: systems.clone(),
                    environments: environments.clone(),
                })
            })
            .collect::<Vec<Grant>>()
    };
    repository.seed_member_access(
        "shared",
        "auth0|one_system",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: every_type(
                SystemScope::Only(vec!["system_a".into()]),
                ALL_ENVIRONMENTS.to_vec(),
            ),
        },
    );
    repository.seed_member_access(
        "shared",
        "auth0|one_environment",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: every_type(SystemScope::All, vec![Environment::Staging]),
        },
    );
    let dynamic: DynWorkspaceRepository = repository.clone();

    for user in ["auth0|one_system", "auth0|one_environment"] {
        let capabilities =
            super::verify_capabilities::derive_mcp_capabilities(&dynamic, &principal(user))
                .await
                .expect("capabilities");
        assert!(capabilities.is_empty(), "{user} got {capabilities:?}");
    }
}
