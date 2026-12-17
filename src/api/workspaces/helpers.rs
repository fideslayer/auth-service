use crate::{
    api::state::AppState,
    auth::{self, AuthenticatedPrincipal},
    error::ServiceError,
    workspaces::{Workspace, WorkspaceMembership, WorkspaceRole},
};
use axum::http::HeaderMap;
pub(super) fn name(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() {
        Err(ServiceError::BadRequest(
            "workspace name is required".into(),
        ))
    } else {
        Ok(value.into())
    }
}
/// Trims the value and returns `None` for an empty one. Otherwise accepts only a canonical
/// `https` URL: no userinfo, query or fragment, and no path tricks such as dot segments or
/// backslashes, which show up as a changed value after URL parsing.
pub(super) fn registry_url(value: Option<String>) -> Result<Option<String>, ServiceError> {
    let Some(value) = value.map(|v| v.trim().trim_end_matches('/').to_owned()) else {
        return Ok(None);
    };
    if value.is_empty() {
        return Ok(None);
    }
    let invalid = || ServiceError::BadRequest("registry URL must be an absolute https URL".into());
    let url = reqwest::Url::parse(&value).map_err(|_| invalid())?;
    let canonical = url.as_str().trim_end_matches('/');
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || canonical != value
        || value.contains('%')
    {
        return Err(invalid());
    }
    Ok(Some(value))
}

/// Browser calls send only the user's bearer token. Server callers also send the service key.
pub(super) async fn user_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthenticatedPrincipal, ServiceError> {
    state.authenticate(headers).await
}

pub(super) async fn principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthenticatedPrincipal, ServiceError> {
    auth::require_service_key(headers, &state.settings)?;
    state.authenticate(headers).await
}
pub(super) async fn require_relation(
    state: &AppState,
    user_id: &str,
    workspace_id: &str,
    relation: &str,
) -> Result<Workspace, ServiceError> {
    let w = state
        .workspace_repository
        .get_workspace(workspace_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if w.archived_at.is_some() {
        return Err(ServiceError::NotFound);
    }
    let m = state
        .workspace_repository
        .get_membership(workspace_id, user_id)
        .await?;
    let allowed =
        m.is_some_and(|membership| relation == "member" || membership.role == WorkspaceRole::Owner);
    if !allowed {
        return Err(ServiceError::Forbidden);
    }
    Ok(w)
}
pub(super) async fn memberships(
    state: &AppState,
    workspace_id: &str,
) -> Result<Vec<WorkspaceMembership>, ServiceError> {
    state
        .workspace_repository
        .list_memberships(workspace_id)
        .await
}

pub(super) async fn prevent_last_owner_change(
    s: &AppState,
    w: &str,
    u: &str,
    current: WorkspaceRole,
) -> Result<(), ServiceError> {
    if current == WorkspaceRole::Owner
        && s.workspace_repository
            .list_memberships(w)
            .await?
            .into_iter()
            .filter(|m| m.role == WorkspaceRole::Owner)
            .count()
            <= 1
    {
        return Err(ServiceError::Conflict(
            "a workspace must retain at least one owner".into(),
        ));
    }
    let _ = u;
    Ok(())
}
