use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Account lifecycle state carried by a verified JWT.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    /// Account is active and may be authorized.
    #[default]
    Active,
    /// Account is suspended and must not be authorized.
    Suspended,
}
