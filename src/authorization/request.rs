use serde::Deserialize;
use utoipa::ToSchema;

use crate::authorization::{context::RequestContext, resource::ResourceAttributes};

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AuthorizationRequest {
    pub action: String,
    pub resource: ResourceAttributes,
    #[serde(default)]
    pub context: RequestContext,
}
