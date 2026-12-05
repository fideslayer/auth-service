use serde::Deserialize;
use utoipa::ToSchema;

use crate::authorization::{
    grant_rules::{person_allows, MemberAccess, PermissionsMode},
    grants::{legacy_actions, GrantQuery, GrantResource},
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

/// Decides a legacy workspace action for a membership. With a resource, every
/// grant action the legacy action maps to must be allowed on it: Edit and Write
/// need both Edit and Create. Without a resource (the service check and the MCP
/// capabilities), only a sole member or a DefaultFull member is allowed.
pub(crate) fn workspace_action_allowed(
    membership: Option<&WorkspaceMembership>,
    access: &MemberAccess,
    sole_member: bool,
    action: WorkspaceAction,
    resource: Option<&ResourceAttributes>,
) -> bool {
    if membership.is_none() {
        return false;
    }
    // Owners keep access management whatever their mode, so a workspace cannot
    // lock itself out with an empty custom grant set.
    if action == WorkspaceAction::ManageAccess
        && membership.is_some_and(|membership| membership.role == WorkspaceRole::Owner)
    {
        return true;
    }
    let Some(resource) = resource else {
        return sole_member || access.mode == PermissionsMode::DefaultFull;
    };
    let Some(resource_type) = GrantResource::from_resource_type(&resource.resource_type) else {
        return false;
    };
    legacy_actions(action).iter().all(|&grant_action| {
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

/// Who may set or reset a membership's permissions_mode: a member whose access
/// covers managing access in the workspace. Owner decision (2026-12-05): only
/// members with access-management rights change it.
#[cfg_attr(not(test), expect(dead_code))] // shortcut: the grant routes PR calls it, then this goes
pub(crate) fn may_manage_permissions_mode(
    membership: Option<&WorkspaceMembership>,
    access: &MemberAccess,
    sole_member: bool,
    workspace_id: &str,
) -> bool {
    let access_resource = ResourceAttributes {
        resource_type: "access".to_string(),
        resource_id: workspace_id.to_string(),
        workspace_id: workspace_id.to_string(),
        classification: None,
        environment: None,
        system_id: None,
    };
    workspace_action_allowed(
        membership,
        access,
        sole_member,
        WorkspaceAction::ManageAccess,
        Some(&access_resource),
    )
}

#[cfg(test)]
#[path = "workspace_action_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "permissions_mode_tests.rs"]
mod permissions_mode_tests;
