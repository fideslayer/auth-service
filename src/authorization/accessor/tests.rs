use std::sync::Arc;

use super::Accessor;
use crate::authorization::resolve;
use crate::authorization::{
    grant_rules::{AgentAccess, MemberAccess, PermissionsMode},
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    resource::{Environment, ResourceAttributes},
    workspace_action::WorkspaceAction,
};
use crate::workspaces::{
    DynWorkspaceRepository, InMemoryWorkspaceRepository, WorkspaceMembership, WorkspaceRole,
};

fn runs(action: GrantAction) -> Vec<Grant> {
    vec![Grant {
        action,
        resource: GrantResource::Runs,
        systems: SystemScope::All,
        environments: ALL_ENVIRONMENTS.to_vec(),
    }]
}

fn run_resource() -> ResourceAttributes {
    ResourceAttributes {
        resource_type: "run".into(),
        resource_id: "run_1".into(),
        workspace_id: "w".into(),
        classification: None,
        environment: Some(Environment::Staging),
        system_id: Some("system_a".into()),
    }
}

/// Two members: `maya` (custom, may view and create runs) and `boss` (default full).
fn repository() -> Arc<InMemoryWorkspaceRepository> {
    let repository = Arc::new(InMemoryWorkspaceRepository::new());
    for (user, role) in [
        ("boss", WorkspaceRole::Owner),
        ("maya", WorkspaceRole::Member),
    ] {
        repository.seed_membership(WorkspaceMembership {
            workspace_id: "w".into(),
            user_id: user.into(),
            role,
        });
    }
    let mut maya = runs(GrantAction::View);
    maya.extend(runs(GrantAction::Create));
    repository.seed_member_access(
        "w",
        "maya",
        MemberAccess {
            mode: PermissionsMode::Custom,
            grants: maya,
        },
    );
    repository
}

async fn accessor(
    repository: &Arc<InMemoryWorkspaceRepository>,
    subject: &str,
) -> Option<Accessor> {
    let dynamic: DynWorkspaceRepository = repository.clone();
    resolve(&dynamic, "w", subject).await.unwrap()
}

fn seed_agent(repository: &InMemoryWorkspaceRepository, mode: PermissionsMode, grants: Vec<Grant>) {
    repository.seed_agent_access(
        "w",
        "agent",
        AgentAccess {
            person_user_id: "maya".into(),
            mode,
        },
    );
    repository.seed_agent_grants("w", "agent", grants);
}

#[tokio::test]
async fn person_is_resolved_as_before_and_unknown_subjects_have_no_access() {
    let repository = repository();
    let boss = accessor(&repository, "boss").await.unwrap();
    assert!(matches!(boss, Accessor::Person(_)));
    assert!(boss.can_enter());
    assert!(accessor(&repository, "stranger").await.is_none());
}

#[tokio::test]
async fn default_agent_follows_its_person_and_never_exceeds_it() {
    let repository = repository();
    seed_agent(&repository, PermissionsMode::DefaultFull, Vec::new());
    let agent = accessor(&repository, "agent").await.unwrap();
    let resource = run_resource();
    assert!(agent.allows(WorkspaceAction::View, Some(&resource)));
    assert!(agent.allows(WorkspaceAction::Run, Some(&resource)));
    assert!(!agent.allows(WorkspaceAction::Delete, Some(&resource)));
}

#[tokio::test]
async fn custom_agent_with_no_rows_is_denied() {
    let repository = repository();
    seed_agent(&repository, PermissionsMode::Custom, Vec::new());
    let agent = accessor(&repository, "agent").await.unwrap();
    assert!(!agent.allows(WorkspaceAction::View, Some(&run_resource())));
    assert!(!agent.allows(WorkspaceAction::View, None));
}

#[tokio::test]
async fn custom_agent_is_narrowed_to_its_rows_and_capped_by_its_person() {
    let repository = repository();
    let mut rows = runs(GrantAction::View);
    rows.extend(runs(GrantAction::Delete));
    seed_agent(&repository, PermissionsMode::Custom, rows);
    let agent = accessor(&repository, "agent").await.unwrap();
    let resource = run_resource();
    assert!(agent.allows(WorkspaceAction::View, Some(&resource)));
    assert!(!agent.allows(WorkspaceAction::Run, Some(&resource)));
    // The agent row allows delete, but its person may not.
    assert!(!agent.allows(WorkspaceAction::Delete, Some(&resource)));
}

#[tokio::test]
async fn agent_of_a_missing_person_has_no_access() {
    let repository = repository();
    repository.seed_agent_access(
        "w",
        "orphan",
        AgentAccess {
            person_user_id: "gone".into(),
            mode: PermissionsMode::DefaultFull,
        },
    );
    assert!(accessor(&repository, "orphan").await.is_none());
}

#[tokio::test]
async fn key_acts_only_through_its_rows() {
    let repository = repository();
    repository.seed_key_grants("w", "key", runs(GrantAction::View));
    let key = accessor(&repository, "key").await.unwrap();
    let resource = run_resource();
    assert!(key.allows(WorkspaceAction::View, Some(&resource)));
    assert!(!key.allows(WorkspaceAction::Run, Some(&resource)));
    assert!(!key.allows(WorkspaceAction::ManageAccess, None));
    repository.seed_key_grants("w", "empty", Vec::new());
    assert!(accessor(&repository, "empty").await.is_none());
}
