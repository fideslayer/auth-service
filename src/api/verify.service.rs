use axum::http::HeaderMap;

use super::state::AppState;
use crate::{auth, error::ServiceError};

pub(crate) async fn verify(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<auth::AuthenticatedPrincipal, ServiceError> {
    auth::require_service_key(headers, &state.settings)?;
    let mut principal = state.authenticate(headers).await?;
    crate::workspaces::ensure_workspace_membership::ensure_workspace_membership(
        &state.client,
        &state.settings,
        &state.workspace_repository,
        &mut principal,
    )
    .await?;
    let profile = state
        .user_capability_repository
        .get_profile(&principal.user_id)
        .await?;
    principal.requested_capabilities = profile
        .requested_capabilities
        .iter()
        .map(|capability| capability.as_str().to_string())
        .collect();
    principal.effective_capabilities = profile.effective_for_scopes(&principal.scopes);
    principal.can_request_write = principal
        .scopes
        .iter()
        .any(|scope| scope == "fideslayer:write");
    Ok(principal)
}
