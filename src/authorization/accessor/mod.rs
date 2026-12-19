mod resolve;
#[cfg(test)]
mod tests;

pub(crate) use resolve::resolve;

use crate::{
    authorization::{
        grant_rules::{agent_allows, key_allows, MemberAccess, PermissionsMode},
        grants::Decide,
        resource::ResourceAttributes,
        workspace_action::{grants_allow, workspace_action_allowed, WorkspaceAction},
    },
    workspaces::{WorkspaceMembership, WorkspaceRole},
};

/// A membership with its mode and rows.
#[derive(Debug)]
pub(crate) struct PersonAccess {
    pub(crate) membership: WorkspaceMembership,
    pub(crate) access: MemberAccess,
    pub(crate) sole_member: bool,
}

/// Who acts in a workspace, with the rows that decide what it may do. The caller
/// is found by its verified token subject, in this order: a person (a
/// membership), an agent (an `agent_permission_modes` row), a key (rows with
/// `key` as principal kind). Anyone else has no access.
#[derive(Debug)]
pub(crate) enum Accessor {
    Person(PersonAccess),
    /// Never wider than its person. `access` holds the agent mode and rows:
    /// `DefaultFull` adds no limit, `Custom` with no rows allows nothing.
    Agent {
        person: PersonAccess,
        access: MemberAccess,
    },
    /// A key acts only through its rows. No rows means no access.
    Key {
        access: MemberAccess,
    },
}

impl Accessor {
    pub(crate) fn allows(
        &self,
        action: WorkspaceAction,
        resource: Option<&ResourceAttributes>,
    ) -> bool {
        match self {
            Self::Person(person) => workspace_action_allowed(
                Some(&person.membership),
                &person.access,
                person.sole_member,
                action,
                resource,
            ),
            Self::Agent { person, access } => {
                person_decision(person, action, resource, &|grants, query| {
                    agent_allows(
                        &access.grants,
                        access.mode,
                        person.access.mode,
                        grants,
                        person.sole_member,
                        query,
                    )
                }) && (access.mode == PermissionsMode::DefaultFull
                    || grants_allow(access, false, false, action, resource, &key_allows))
            }
            Self::Key { access } => {
                grants_allow(access, false, false, action, resource, &key_allows)
            }
        }
    }
}

fn person_decision(
    person: &PersonAccess,
    action: WorkspaceAction,
    resource: Option<&ResourceAttributes>,
    decide: Decide<'_>,
) -> bool {
    let owner = person.membership.role == WorkspaceRole::Owner;
    grants_allow(
        &person.access,
        person.sole_member,
        owner,
        action,
        resource,
        decide,
    )
}
