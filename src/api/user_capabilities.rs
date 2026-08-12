use axum::{extract::State, http::HeaderMap, Json};
use serde::Deserialize;
use utoipa::ToSchema;

use super::state::AppState;
use crate::{error::ServiceError, user_capabilities::UserCapabilityProfile};

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct ReplaceUserCapabilityProfileRequest {
    /// The complete requested read/write capability set.
    pub(crate) requested_capabilities: Vec<crate::user_capabilities::CustomAgentCapability>,
}

/// Gets the authenticated user's requested Custom Agent capabilities.
#[utoipa::path(
    get,
    path = "/v1/me/custom-agent/capabilities",
    tag = "custom agent",
    security(("bearer_auth" = [])),
    responses((status = 200, body = UserCapabilityProfile), (status = 401))
)]
pub(crate) async fn get_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserCapabilityProfile>, ServiceError> {
    let principal = state.authenticate(&headers).await?;
    Ok(Json(
        state
            .user_capability_repository
            .get_profile(&principal.user_id)
            .await?,
    ))
}

/// Replaces the authenticated user's requested Custom Agent capabilities.
#[utoipa::path(
    put,
    path = "/v1/me/custom-agent/capabilities",
    tag = "custom agent",
    request_body = ReplaceUserCapabilityProfileRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, body = UserCapabilityProfile), (status = 400), (status = 401))
)]
pub(crate) async fn replace_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReplaceUserCapabilityProfileRequest>,
) -> Result<Json<UserCapabilityProfile>, ServiceError> {
    let principal = state.authenticate(&headers).await?;
    let profile = UserCapabilityProfile {
        requested_capabilities: request.requested_capabilities,
    }
    .validate()?;
    Ok(Json(
        state
            .user_capability_repository
            .replace_profile(&principal.user_id, profile)
            .await?,
    ))
}
