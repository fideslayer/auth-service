use axum::{extract::State, http::HeaderMap, Json};

use super::state::AppState;
use crate::{auth, error::ServiceError};

#[utoipa::path(
    post,
    path = "/v1/github-actions/verify",
    tag = "auth",
    security(
        ("service_key" = []),
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "Verified GitHub Actions run claims", body = auth::GithubActionsClaims),
        (status = 401, description = "Missing or invalid service key or GitHub OIDC token"),
        (status = 500, description = "Verification service failure")
    )
)]
pub(crate) async fn verify_github_actions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<auth::GithubActionsClaims>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let claims = auth::verify_github_actions_token(
        &headers,
        &state.client,
        &state.settings,
        &state.github_cache,
    )
    .await?;
    Ok(Json(claims))
}
