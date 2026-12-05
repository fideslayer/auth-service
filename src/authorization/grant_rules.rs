use crate::authorization::grants::{allows, approve_only_on_runs, Grant, GrantQuery};

/// A person's effective access. No explicit grants, or a sole member, means full access.
pub(crate) fn person_allows(explicit: &[Grant], sole_member: bool, query: &GrantQuery<'_>) -> bool {
    if sole_member || explicit.is_empty() {
        return approve_only_on_runs(query);
    }
    allows(explicit, query)
}

/// An agent's effective access: its own grants (none means no narrowing) and its
/// person's effective access.
pub(crate) fn agent_allows(
    agent: &[Grant],
    person: &[Grant],
    sole_member: bool,
    query: &GrantQuery<'_>,
) -> bool {
    person_allows(person, sole_member, query) && (agent.is_empty() || allows(agent, query))
}

#[cfg(test)]
#[path = "grant_rule_tests.rs"]
mod tests;
