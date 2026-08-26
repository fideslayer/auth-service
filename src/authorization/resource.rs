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
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
            Self::Confidential => "confidential",
            Self::Restricted => "restricted",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Environment {
    Production,
    Staging,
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
}

#[cfg(test)]
#[path = "resource_tests.rs"]
mod tests;
