use serde::Deserialize;
use utoipa::ToSchema;

use crate::authorization::{
    context::RequestContext, resource::ResourceAttributes, workspace_action::WorkspaceAction,
};

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AuthorizationRequest {
    pub action: WorkspaceAction,
    pub resource: ResourceAttributes,
    #[serde(default)]
    pub context: RequestContext,
}
