use serde::Deserialize;
use utoipa::ToSchema;

pub(crate) const ENVIRONMENT_PROMPT_LIBRARY_RESOURCE_TYPE: &str = "environment_prompt_library";

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ResourceAttributes {
    /// `environment_prompt_library` is one workspace-scoped resource, never an individual environment key.
    pub resource_type: String,
    /// For `environment_prompt_library`, this must exactly equal `workspace_id`.
    pub resource_id: String,
    /// The workspace that owns this resource.
    pub workspace_id: String,
    #[serde(default)]
    pub classification: Option<String>,
    #[serde(default)]
    pub environment: Option<String>,
}

pub(crate) fn is_environment_prompt_library(resource_type: &str) -> bool {
    resource_type == ENVIRONMENT_PROMPT_LIBRARY_RESOURCE_TYPE
}
