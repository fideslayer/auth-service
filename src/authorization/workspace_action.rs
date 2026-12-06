use serde::Deserialize;
use utoipa::ToSchema;

use crate::authorization::{
    grant_rules::{person_allows, MemberAccess, PermissionsMode},
    grants::{legacy_actions, GrantQuery, GrantResource, ALL_RESOURCES},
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
        }
    }
}

/// Decides a legacy workspace action for a member. A missing membership is
/// denied by the caller. Owners always keep ManageAccess. ManageAccess is always
/// checked on the Access resource, never on the request's resource type.
///
/// With a resource, every grant action the legacy action maps to must be allowed
/// on the resource's type, System and environment. An unknown resource type
/// passes only sole and default-full members.
///
/// Without a resource (the service check and the MCP capabilities), a sole or
/// default-full member is allowed. A custom member needs ManageAccess on the
/// Access resource, or, for any other action, the mapped actions on every
/// resource type. A Flows-only row never grants workspace-wide access.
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
    let full = sole_member || access.mode == PermissionsMode::DefaultFull;
    let owner = membership.role == WorkspaceRole::Owner;
    if action == WorkspaceAction::ManageAccess && owner {
        return true;
    }
    let mapped = legacy_actions(action);
    let Some(resource) = resource else {
        if full {
            return true;
        }
        if action == WorkspaceAction::ManageAccess {
            return mapped.iter().all(|&grant_action| {
                person_allows(
                    access.mode,
                    &access.grants,
                    sole_member,
                    &GrantQuery {
                        action: grant_action,
                        resource: GrantResource::Access,
                        system_id: None,
                        environment: None,
                    },
                )
            });
        }
        return mapped.iter().all(|&grant_action| {
            ALL_RESOURCES.iter().all(|&resource_type| {
                access
                    .grants
                    .iter()
                    .any(|grant| grant.action == grant_action && grant.resource == resource_type)
            })
        });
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
        person_allows(
            access.mode,
            &access.grants,
            sole_member,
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
#[path = "permissions_mode_tests.rs"]
mod permissions_mode_tests;
