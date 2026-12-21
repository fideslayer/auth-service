//! The capability list of an agent and of a key follows their rows, and `/v1/verify`
//! gives them no workspace of their own.

use super::{
    mcp_capability_tests::principal, verify_capabilities::derive_mcp_capabilities,
    workspace_access_api_tests::seed_workspace,
};
use crate::auth::CredentialType;
use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess, PermissionsMode},
    grants::{Grant, GrantAction, SystemScope, ALL_ENVIRONMENTS, ALL_RESOURCES},
};
use crate::workspaces::{
    ensure_workspace_membership::ensure_workspace_membership, DynWorkspaceRepository,
    GrantRepository, InMemoryWorkspaceRepository, WorkspaceMembership, WorkspaceRole,
};
use std::sync::Arc;

fn rows(actions: &[GrantAction]) -> Vec<Grant> {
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

/// `maya` is a custom member who may view, create and edit everything.
fn repository() -> Arc<InMemoryWorkspaceRepository> {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    seed_workspace(&repository, "shared");
    for (user, role) in [
        ("auth0|owner", WorkspaceRole::Owner),
        ("auth0|maya", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "shared".into(),
            user_id: user.into(),
            role,
        });
    }
    repository.seed_member_access(
        "shared",
        "auth0|maya",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: rows(&[GrantAction::View, GrantAction::Create, GrantAction::Edit]),
        },
    );
    repository
}

/// What `/v1/verify` does for a subject: find its workspaces, then its capabilities.
async fn verify(
    repository: &Arc<InMemoryWorkspaceRepository>,
    subject: &str,
) -> (Vec<String>, Vec<String>) {
    let dynamic: DynWorkspaceRepository = repository.clone();
    let mut subject = principal(subject);
    subject.workspace_ids.clear();
    ensure_workspace_membership(&dynamic, &mut subject)
        .await
        .unwrap();
    let capabilities = derive_mcp_capabilities(&dynamic, &subject).await.unwrap();
    (subject.workspace_ids, capabilities)
}

#[tokio::test]
async fn an_agent_is_counted_by_its_rows_and_gets_no_workspace_of_its_own() {
    let repository = repository();
    repository.seed_agent_access(
        "shared",
        "agent|maya",
        AgentAccess {
            person_user_id: "auth0|maya".into(),
            mode: PermissionsMode::Custom,
        },
    );
    let (workspaces, capabilities) = verify(&repository, "agent|maya").await;
    assert_eq!(
        (workspaces, capabilities),
        (vec!["shared".to_string()], vec![])
    );
    repository.seed_agent_grants("shared", "agent|maya", rows(&[GrantAction::View]));
    let (_, capabilities) = verify(&repository, "agent|maya").await;
    assert_eq!(capabilities, ["read"]);
}

#[tokio::test]
async fn a_default_agent_follows_its_person_and_a_key_follows_its_rows() {
    let repository = repository();
    repository.seed_agent_access(
        "shared",
        "agent|maya",
        AgentAccess {
            person_user_id: "auth0|maya".into(),
            mode: PermissionsMode::DefaultFull,
        },
    );
    let (_, capabilities) = verify(&repository, "agent|maya").await;
    assert_eq!(capabilities, ["read", "write"]);
    repository.seed_key_grants("shared", "key|ci", rows(&[GrantAction::View]));
    let (workspaces, capabilities) = verify(&repository, "key|ci").await;
    assert_eq!(
        (workspaces, capabilities),
        (vec!["shared".to_string()], vec!["read".to_string()])
    );
}

#[tokio::test]
async fn a_subject_with_no_row_still_gets_a_workspace_of_its_own_as_before() {
    let repository = repository();
    let (workspaces, _) = verify(&repository, "auth0|newcomer").await;
    assert_eq!(workspaces.len(), 1);
    assert_ne!(workspaces[0], "shared");
    assert!(repository
        .list_principal_workspaces("auth0|newcomer")
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn a_revoked_machine_subject_gets_no_default_workspace() {
    let repository = repository();
    let dynamic: DynWorkspaceRepository = repository.clone();
    let mut subject = principal("api|revoked");
    subject.workspace_ids.clear();
    subject.credential_type = Some(CredentialType::ApiToken);
    ensure_workspace_membership(&dynamic, &mut subject)
        .await
        .unwrap();
    assert!(subject.workspace_ids.is_empty());
    assert!(repository
        .list_principal_workspaces("api|revoked")
        .await
        .unwrap()
        .is_empty());
}
