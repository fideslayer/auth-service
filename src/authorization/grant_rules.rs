use crate::authorization::{
    grant_presets::{preset_grants, WorkspacePreset},
    grants::{allows, Grant, GrantQuery},
};

/// How a membership's access is decided.
///
/// Owner decision (2026-12-05, in chat): "existing members have full access for
/// all attributes, also if a user is alone in a workspace they have access to all".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PermissionsMode {
    /// No grants were ever set: the member has the MemberFull preset.
    DefaultFull,
    /// The grant rows are the whole access. No rows means no access.
    Custom,
}

/// A person's access. A sole member of a workspace always has full access.
pub(crate) fn person_allows(
    mode: PermissionsMode,
    explicit: &[Grant],
    sole_member: bool,
    query: &GrantQuery<'_>,
) -> bool {
    if sole_member {
        return true;
    }
    match mode {
        PermissionsMode::DefaultFull => allows(&preset_grants(WorkspacePreset::MemberFull), query),
        PermissionsMode::Custom => allows(explicit, query),
    }
}

/// An agent's access. Its mode works like a member's: DefaultFull means its
/// person's access (no grants ever set); Custom means its rows are the whole
/// agent access, so no rows means no access. An agent is narrowed from its
/// person, never wider.
///
/// Owner words (2026-12-05): "every person have its own user, its mcp user i.e.
/// its agent" and "the agent of ofek can write all but not delete anything".
pub(crate) fn agent_allows(
    agent: &[Grant],
    agent_mode: PermissionsMode,
    person_mode: PermissionsMode,
    person: &[Grant],
    sole_member: bool,
    query: &GrantQuery<'_>,
) -> bool {
    person_allows(person_mode, person, sole_member, query)
        && (agent_mode == PermissionsMode::DefaultFull || allows(agent, query))
}

/// A workspace key acts only through its grant rows. No rows means no access.
pub(crate) fn key_allows(grants: &[Grant], query: &GrantQuery<'_>) -> bool {
    allows(grants, query)
}

#[cfg(test)]
#[path = "grant_rule_tests.rs"]
mod tests;
