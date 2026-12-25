#[cfg(test)]
mod in_memory;
#[cfg(test)]
mod mod_tests;
mod postgres;
mod repository;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[cfg(test)]
pub use in_memory::InMemoryUserCapabilityRepository;
pub use postgres::PostgresUserCapabilityRepository;
pub use repository::{DynUserCapabilityRepository, UserCapabilityRepository};

/// A capability a user may request for their Custom Agent.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CustomAgentCapability {
    /// Read data the agent is authorized to access.
    Read,
    /// Write data only when the verified bearer scope also permits it.
    Write,
}

impl CustomAgentCapability {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
        }
    }

    pub(crate) const fn required_scope(self) -> &'static str {
        match self {
            Self::Read => "fideslayer:read",
            Self::Write => "fideslayer:write",
        }
    }
}

/// A user's requested Custom Agent capabilities.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserCapabilityProfile {
    /// Requested capabilities, restricted to the read/write allowlist.
    pub requested_capabilities: Vec<CustomAgentCapability>,
    /// Timestamp of the most recent persisted profile update, when available.
    #[serde(default, with = "crate::clock::option_rfc3339")]
    #[schema(value_type = Option<String>, format = DateTime)]
    pub updated_at: Option<Timestamp>,
}

impl UserCapabilityProfile {
    pub(crate) fn validate(self) -> Result<Self, crate::error::ServiceError> {
        let mut seen = std::collections::HashSet::new();
        if self
            .requested_capabilities
            .iter()
            .any(|capability| !seen.insert(capability.as_str()))
        {
            return Err(crate::error::ServiceError::BadRequest(
                "requested_capabilities must not contain duplicates".to_string(),
            ));
        }
        Ok(self)
    }

    pub(crate) fn effective_for_scopes(&self, scopes: &[String]) -> Vec<String> {
        self.requested_capabilities
            .iter()
            .filter(|capability| {
                scopes
                    .iter()
                    .any(|scope| scope == capability.required_scope())
            })
            .map(|capability| capability.as_str().to_string())
            .collect()
    }
}
