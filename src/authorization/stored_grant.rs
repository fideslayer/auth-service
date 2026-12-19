use crate::authorization::{grant_rules::PermissionsMode, grants::Grant};

/// The kind of principal a grant row belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrincipalKind {
    Person,
    Agent,
    Key,
}

impl PrincipalKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Agent => "agent",
            Self::Key => "key",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "person" => Some(Self::Person),
            "agent" => Some(Self::Agent),
            "key" => Some(Self::Key),
            _ => None,
        }
    }
}

/// A grant row to write. `created_by` is the owner who sets it.
#[derive(Debug, Clone)]
pub(crate) struct NewGrant {
    pub(crate) kind: PrincipalKind,
    pub(crate) principal_id: String,
    pub(crate) grant: Grant,
    pub(crate) created_by: String,
}

/// A grant row as stored, with its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredGrant {
    pub(crate) id: String,
    pub(crate) kind: PrincipalKind,
    pub(crate) principal_id: String,
    pub(crate) grant: Grant,
}

/// An agent's stored mode row, with the agent id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AgentMode {
    pub(crate) agent_principal_id: String,
    pub(crate) person_user_id: String,
    pub(crate) mode: PermissionsMode,
}
