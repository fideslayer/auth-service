use axum::http::HeaderMap;

use crate::{
    api::state::AppState,
    auth::{self, AuthenticatedPrincipal},
    authorization::openfga,
    error::ServiceError,
    workspaces::{Workspace, WorkspaceMembership, WorkspaceRole},
};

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

pub(super) fn fga(state: &AppState) -> Result<(&str, &str, &str), ServiceError> {
    match (
        state.settings.openfga_api_url.as_deref(),
        state.settings.openfga_store_id.as_deref(),
        state.settings.openfga_authorization_model_id.as_deref(),
    ) {
        (Some(api_url), Some(store_id), Some(model_id)) => Ok((api_url, store_id, model_id)),
        _ => Err(ServiceError::Configuration(
            "OpenFGA is required for workspace authorization".into(),
        )),
    }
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
    let workspace = state
        .workspace_repository
        .get_workspace(workspace_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if workspace.archived_at.is_some() {
        return Err(ServiceError::NotFound);
    }

    let (api_url, store_id, model_id) = fga(state)?;
    if !openfga::check_workspace_relation(
        &state.client,
        api_url,
        store_id,
        model_id,
        user_id,
        relation,
        workspace_id,
    )
    .await?
    {
        return Err(ServiceError::Forbidden);
    }
    Ok(workspace)
}

pub(super) async fn memberships(
    state: &AppState,
    workspace_id: &str,
) -> Result<Vec<WorkspaceMembership>, ServiceError> {
    let (api_url, store_id, model_id) = fga(state)?;
    openfga::list_workspace_relationships(
        &state.client,
        api_url,
        store_id,
        model_id,
        workspace_id,
        &["owner", "member"],
    )
    .await
    .map(|tuples| {
        tuples
            .into_iter()
            .map(|(user_id, role)| WorkspaceMembership {
                workspace_id: workspace_id.into(),
                user_id,
                role: if role == "owner" {
                    WorkspaceRole::Owner
                } else {
                    WorkspaceRole::Member
                },
            })
            .collect()
    })
}
