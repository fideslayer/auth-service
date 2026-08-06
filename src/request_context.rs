use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct RequestContext {
    #[serde(default)]
    pub mfa_required: bool,
}
