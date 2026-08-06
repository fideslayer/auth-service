use serde::Deserialize;
use utoipa::ToSchema;

use crate::authorization::{
    request_context::RequestContext, resource_attributes::ResourceAttributes,
};

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AuthorizationRequest {
    pub action: String,
    pub resource: ResourceAttributes,
    #[serde(default)]
    pub context: RequestContext,
}
