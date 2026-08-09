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
    let decision = authorization::evaluate(&subject, &request);
    if !decision.allow {
        return Ok(Json(decision));
    }
    let (Some(api_url), Some(store_id), Some(model_id)) = (
        state.settings.openfga_api_url.as_deref(),
        state.settings.openfga_store_id.as_deref(),
        state.settings.openfga_authorization_model_id.as_deref(),
    ) else {
        return Ok(Json(decision));
    };
    let allowed = authorization::openfga::check_allowed(
        &state.client,
        api_url,
        store_id,
        model_id,
        &subject.user_id,
        &request,
    )
    .await?;
    Ok(Json(if allowed {
        decision
    } else {
        authorization::decision::deny("relationship_denied")
    }))
}
