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
        &state.workspace_repository,
        &mut principal,
    )
    .await?;
    principal.effective_capabilities = super::verify_capabilities::derive_mcp_capabilities(
        &state.workspace_repository,
        &principal,
    )
    .await?;
    principal.can_request_write = principal
        .effective_capabilities
        .iter()
        .any(|capability| capability == "write");
    Ok(principal)
}
