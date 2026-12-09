use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Classification {
    Public,
    Internal,
    Confidential,
    Restricted,
}

impl Classification {
    pub(crate) const fn rank(self) -> u8 {
        match self {
            Self::Public => 0,
            Self::Internal => 1,
            Self::Confidential => 2,
            Self::Restricted => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Environment {
    Production,
    Staging,
    /// Non-production. `/authorize` checks it like Staging: the production-only
    /// clearance and MFA rule does not apply.
    Preview,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ResourceAttributes {
    pub resource_type: String,
    pub resource_id: String,
    pub workspace_id: String,
    #[serde(default)]
    pub classification: Option<Classification>,
    #[serde(default)]
    pub environment: Option<Environment>,
    /// The System the resource belongs to. Narrow grants need it.
    #[serde(default)]
    #[expect(dead_code)] // shortcut: the wiring PR reads it, then this goes
    pub system_id: Option<String>,
}

#[cfg(test)]
#[path = "resource_tests.rs"]
mod tests;
