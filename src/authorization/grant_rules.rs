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

/// An agent's access: its own grants (none means no narrowing) and its person's
/// access. An agent with no grants gets exactly its person's access.
///
/// Owner words (2026-12-05): "every person have its own user, its mcp user i.e.
/// its agent" and "the agent of ofek can write all but not delete anything".
/// An agent is narrowed from its person, never wider.
pub(crate) fn agent_allows(
    agent: &[Grant],
    mode: PermissionsMode,
    person: &[Grant],
    sole_member: bool,
    query: &GrantQuery<'_>,
) -> bool {
    person_allows(mode, person, sole_member, query) && (agent.is_empty() || allows(agent, query))
}

/// A workspace key acts only through its grant rows. No rows means no access.
pub(crate) fn key_allows(grants: &[Grant], query: &GrantQuery<'_>) -> bool {
    allows(grants, query)
}

#[cfg(test)]
#[path = "grant_rule_tests.rs"]
mod tests;
