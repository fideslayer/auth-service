use super::workspace_access_api_tests::seed_workspace;
use crate::auth::{AccountStatus, AuthenticatedPrincipal};
use crate::authorization::grant_rules::{MemberAccess, PermissionsMode};
use crate::authorization::grants::{
    Grant, GrantAction, SystemScope, ALL_ENVIRONMENTS, ALL_RESOURCES,
};
use crate::workspaces::{
    DynWorkspaceRepository, InMemoryWorkspaceRepository, WorkspaceMembership, WorkspaceRole,
};
use std::sync::Arc;

pub(super) fn principal(user_id: &str) -> AuthenticatedPrincipal {
    AuthenticatedPrincipal {
        user_id: user_id.into(),
        auth0_sub: user_id.into(),
        email: None,
        email_verified: true,
        workspace_ids: vec!["shared".into()],
        workspace_roles: Default::default(),
        scopes: Vec::new(),
        requested_capabilities: Vec::new(),
        effective_capabilities: Vec::new(),
        can_request_write: false,
        department: None,
        plan: None,
        clearance: None,
        account_status: AccountStatus::Active,
        mfa_verified: true,
        name: None,
        client_name: None,
        client_id: None,
        credential_type: None,
    }
}

fn rows_everywhere(actions: &[GrantAction]) -> Vec<Grant> {
    actions
        .iter()
        .flat_map(|&action| {
            ALL_RESOURCES.iter().map(move |&resource| Grant {
                action,
                resource,
                systems: SystemScope::All,
                environments: ALL_ENVIRONMENTS.to_vec(),
            })
        })
        .collect()
}

#[tokio::test]
async fn mcp_capabilities_follow_custom_grant_rows() {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "shared");
    for (user, role) in [
        ("auth0|owner", WorkspaceRole::Owner),
        ("auth0|viewer", WorkspaceRole::Member),
        ("auth0|none", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "shared".into(),
            user_id: user.into(),
            role,
        });
    }
    repository.seed_member_access(
        "shared",
        "auth0|viewer",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: rows_everywhere(&[GrantAction::View, GrantAction::Create, GrantAction::Edit]),
        },
    );
    repository.seed_member_access(
        "shared",
        "auth0|none",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: Vec::new(),
        },
    );
    let dynamic: DynWorkspaceRepository = repository.clone();

    let viewer =
        super::verify_capabilities::derive_mcp_capabilities(&dynamic, &principal("auth0|viewer"))
            .await
            .expect("capabilities");
    let none =
        super::verify_capabilities::derive_mcp_capabilities(&dynamic, &principal("auth0|none"))
            .await
            .expect("capabilities");

    assert_eq!(viewer, vec!["read".to_string(), "write".to_string()]);
    assert!(none.is_empty());
}
