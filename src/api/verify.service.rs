use axum::http::HeaderMap;

use super::state::AppState;
use crate::{auth, error::ServiceError};

pub(crate) async fn verify(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<auth::AuthenticatedPrincipal, ServiceError> {
    auth::require_service_key(headers, &state.settings)?;
    state.authenticate(headers).await
}
