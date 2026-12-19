use serde::Deserialize;
use utoipa::ToSchema;

use super::workspace_action_scope::resource_free_allowed;
use crate::authorization::{
    grant_rules::{person_allows, MemberAccess, PermissionsMode},
    grants::{legacy_actions, Decide, GrantQuery, GrantResource},
    resource::ResourceAttributes,
};
use crate::workspaces::{WorkspaceMembership, WorkspaceRole};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkspaceAction {
    View,
    Read,
    Edit,
    Write,
    Run,
    ManageAccess,
    Delete,
    Approve,
}

impl WorkspaceAction {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Read => "read",
            Self::Edit => "edit",
            Self::Write => "write",
            Self::Run => "run",
            Self::ManageAccess => "manage_access",
            Self::Delete => "delete",
            Self::Approve => "approve",
        }
    }
}

/// Decides a legacy workspace action for a member. A missing membership is denied
/// by the caller. Owners always keep `ManageAccess`, on the Access resource.
pub(crate) fn workspace_action_allowed(
    membership: Option<&WorkspaceMembership>,
    access: &MemberAccess,
    sole_member: bool,
    action: WorkspaceAction,
    resource: Option<&ResourceAttributes>,
) -> bool {
    let Some(membership) = membership else {
        return false;
    };
    let owner = membership.role == WorkspaceRole::Owner;
    grants_allow(
        access,
        sole_member,
        owner,
        action,
        resource,
        &|grants, query| person_allows(access.mode, grants, sole_member, query),
    )
}

/// Decides a legacy action from a principal's mode and rows, each query decided
/// by `decide` (the person, agent or key rule). With a resource, each mapped
/// action must hold on its type, System and environment. Without one, only
/// rows covering every System and environment count. Only an owner person
/// passes `owner`: agents and keys never get the `ManageAccess` shortcut.
pub(crate) fn grants_allow(
    access: &MemberAccess,
    sole_member: bool,
    owner: bool,
    action: WorkspaceAction,
    resource: Option<&ResourceAttributes>,
    decide: Decide<'_>,
) -> bool {
    let full = sole_member || access.mode == PermissionsMode::DefaultFull;
    if action == WorkspaceAction::ManageAccess && owner {
        return true;
    }
    let mapped = legacy_actions(action);
    let Some(resource) = resource else {
        if full {
            return true;
        }
        return resource_free_allowed(access, action, mapped, decide);
    };
    let resource_type = if action == WorkspaceAction::ManageAccess {
        Some(GrantResource::Access)
    } else {
        GrantResource::from_resource_type(&resource.resource_type)
    };
    let Some(resource_type) = resource_type else {
        return full;
    };
    mapped.iter().all(|&grant_action| {
        decide(
            &access.grants,
            &GrantQuery {
                action: grant_action,
                resource: resource_type,
                system_id: resource.system_id.as_deref(),
                environment: resource.environment,
            },
        )
    })
}

#[cfg(test)]
#[path = "workspace_action_fixtures.rs"]
mod workspace_action_fixtures;

#[cfg(test)]
#[path = "workspace_action_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "workspace_action_scope_tests.rs"]
mod scope_tests;

#[cfg(test)]
#[path = "workspace_action_unknown_type_tests.rs"]
mod unknown_type_tests;

#[cfg(test)]
#[path = "workspace_action_narrow_tests.rs"]
mod narrow_tests;

#[cfg(test)]
#[path = "workspace_action_access_tests.rs"]
mod access_tests;

#[cfg(test)]
#[path = "workspace_action_approve_tests.rs"]
mod approve_tests;
