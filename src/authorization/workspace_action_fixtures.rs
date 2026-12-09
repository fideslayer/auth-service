use crate::authorization::{
    grant_rules::{MemberAccess, PermissionsMode},
    grants::{Grant, GrantAction, GrantResource, SystemScope, ALL_ENVIRONMENTS},
    resource::{Environment, ResourceAttributes},
};
use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

pub(super) fn membership_with(role: WorkspaceRole) -> WorkspaceMembership {
    WorkspaceMembership {
        workspace_id: "workspace_1".to_string(),
        user_id: "user_1".to_string(),
        role,
    }
}

pub(super) fn member() -> WorkspaceMembership {
    membership_with(WorkspaceRole::Member)
}

pub(super) fn resource(
    resource_type: &str,
    environment: Option<Environment>,
) -> ResourceAttributes {
    ResourceAttributes {
        resource_type: resource_type.to_string(),
        resource_id: "resource_1".to_string(),
        workspace_id: "workspace_1".to_string(),
        classification: None,
        environment,
        system_id: Some("system_a".to_string()),
    }
}

pub(super) fn custom(grants: Vec<Grant>) -> MemberAccess {
    MemberAccess {
        mode: PermissionsMode::Custom,
        grants,
    }
}

pub(super) fn default_full() -> MemberAccess {
    MemberAccess {
        mode: PermissionsMode::DefaultFull,
        grants: Vec::new(),
    }
}

pub(super) fn rows_on(resource: GrantResource, actions: &[GrantAction]) -> Vec<Grant> {
    actions
        .iter()
        .map(|&action| Grant {
            action,
            resource,
            systems: SystemScope::All,
            environments: ALL_ENVIRONMENTS.to_vec(),
        })
        .collect()
}
