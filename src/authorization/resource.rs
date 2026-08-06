use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ResourceAttributes {
    pub resource_type: String,
    pub resource_id: String,
    pub workspace_id: String,
    #[serde(default)]
    pub classification: Option<String>,
    #[serde(default)]
    pub environment: Option<String>,
}
