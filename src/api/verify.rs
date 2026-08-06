use axum::{extract::State, http::HeaderMap, Json};

use super::state::AppState;
use crate::{auth, error::ServiceError};

#[utoipa::path(
    post,
    path = "/v1/verify",
    tag = "auth",
    security(
        ("service_key" = []),
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "Authenticated principal", body = auth::AuthenticatedPrincipal),
        (status = 401, description = "Missing or invalid credentials"),
        (status = 500, description = "Verification service failure")
    )
)]
pub(crate) async fn verify(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<auth::AuthenticatedPrincipal>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    Ok(Json(
        auth::verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?,
    ))
}
