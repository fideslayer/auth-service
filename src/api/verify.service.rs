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
    let mut memberships = Vec::new();
    for workspace_id in &principal.workspace_ids {
        if let Some(membership) = state
            .workspace_repository
            .get_membership(workspace_id, &principal.user_id)
            .await?
        {
            memberships.push(membership);
        }
    }
    principal.effective_capabilities = ["read", "write"]
        .into_iter()
        .filter(|capability| {
            memberships.iter().any(|membership| {
                crate::authorization::workspace_action_allowed(Some(membership), capability)
            })
        })
        .map(str::to_owned)
        .collect();
    principal.can_request_write = principal
        .effective_capabilities
        .iter()
        .any(|capability| capability == "write");
    Ok(principal)
}
