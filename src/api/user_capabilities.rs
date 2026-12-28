use crate::api::json_body::JsonBody;
use axum::{extract::State, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::state::AppState;
use crate::{
    error::ServiceError,
    user_capabilities::{CustomAgentCapability, UserCapabilityProfile},
};

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct ReplaceUserCapabilityProfileRequest {
    /// The complete requested read/write capability set.
    pub(crate) requested_capabilities: Vec<CustomAgentCapability>,
}

/// Self-service view of a user's bounded Custom Agent capability profile.
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct UserCapabilityProfileResponse {
    /// Capabilities explicitly requested by the signed-in user.
    requested_capabilities: Vec<CustomAgentCapability>,
    /// Requested capabilities that are currently usable with this verified bearer token.
    effective_capabilities: Vec<String>,
    /// Whether the verified bearer token may request write access.
    can_request_write: bool,
    /// Profile update timestamp when available from the persistence backend.
    updated_at: Option<String>,
}

impl UserCapabilityProfileResponse {
    fn from_profile(profile: UserCapabilityProfile, scopes: &[String]) -> Self {
        Self {
            effective_capabilities: profile.effective_for_scopes(scopes),
            can_request_write: scopes.iter().any(|scope| scope == "fideslayer:write"),
            updated_at: profile.updated_at.map(crate::clock::to_rfc3339),
            requested_capabilities: profile.requested_capabilities,
        }
    }
}

/// Gets the authenticated user's requested Custom Agent capabilities.
#[utoipa::path(
    get,
    path = "/v1/me/custom-agent/capabilities",
    tag = "custom agent",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Successful response", body = UserCapabilityProfileResponse), (status = 401, description = "Missing or invalid credentials"))
)]
pub(crate) async fn get_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserCapabilityProfileResponse>, ServiceError> {
    let principal = state.authenticate(&headers).await?;
    let profile = state
        .user_capability_repository
        .get_profile(&principal.user_id)
        .await?;
    Ok(Json(UserCapabilityProfileResponse::from_profile(
        profile,
        &principal.scopes,
    )))
}

/// Replaces the authenticated user's requested Custom Agent capabilities.
#[utoipa::path(
    put,
    path = "/v1/me/custom-agent/capabilities",
    tag = "custom agent",
    request_body = ReplaceUserCapabilityProfileRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Successful response", body = UserCapabilityProfileResponse), (status = 400, description = "Invalid request"), (status = 401, description = "Missing or invalid credentials"), (status = 422, description = "Request failed validation"))
)]
pub(crate) async fn replace_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<JsonBody<ReplaceUserCapabilityProfileRequest>, ServiceError>,
) -> Result<Json<UserCapabilityProfileResponse>, ServiceError> {
    let principal = state.authenticate(&headers).await?;
    let JsonBody(request) = body?;
    let profile = UserCapabilityProfile {
        requested_capabilities: request.requested_capabilities,
        updated_at: None,
    }
    .validate()?;
    let profile = state
        .user_capability_repository
        .replace_profile(&principal.user_id, profile)
        .await?;
    Ok(Json(UserCapabilityProfileResponse::from_profile(
        profile,
        &principal.scopes,
    )))
}
