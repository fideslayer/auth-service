use axum::{extract::State, http::HeaderMap, Json};

use super::state::AppState;
use crate::{auth, authorization, error::ServiceError};

#[utoipa::path(
    post,
    path = "/v1/authorize",
    tag = "auth",
    request_body = authorization::AuthorizationRequest,
    security(
        ("service_key" = []),
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "ABAC authorization decision", body = authorization::AuthorizationDecision),
        (status = 401, description = "Missing or invalid credentials"),
        (status = 500, description = "Verification service failure")
    )
)]
pub(crate) async fn authorize(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<authorization::AuthorizationRequest>,
) -> Result<Json<authorization::AuthorizationDecision>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let subject =
        auth::verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?;
    Ok(Json(authorization::evaluate(&subject, &request)))
}
