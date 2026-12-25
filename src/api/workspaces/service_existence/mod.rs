//! Tells a trusted internal caller which Workspace ids still exist.
//!
//! `POST /v1/service/workspaces/existence` requires the internal service key. Registry uses it
//! to find the data of Workspaces that were deleted here: an id with `exists: false` has no row
//! in this service. An archived Workspace still has its row, so it reports `exists: true`.

use crate::api::json_body::JsonBody;
use std::collections::HashSet;

use axum::{extract::State, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{api::state::AppState, auth, error::ServiceError};

/// The most ids one request may ask about.
const MAX_WORKSPACE_IDS: usize = 500;

#[derive(Debug, Deserialize, ToSchema)]
/// Asks which of the given Workspace ids still exist.
pub(crate) struct WorkspaceExistenceRequest {
    /// Workspace ids to look up: 1 to 500 ids.
    pub(crate) workspace_ids: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
/// Whether one Workspace id still has a row in this service.
pub(crate) struct WorkspaceExistence {
    /// The Workspace id that was asked about.
    pub(crate) workspace_id: String,
    /// True when the Workspace row exists, archived or not.
    pub(crate) exists: bool,
}

#[derive(Debug, Serialize, ToSchema)]
/// One entry per distinct requested id, in request order.
pub(crate) struct WorkspaceExistenceResponse {
    /// The answers.
    pub(crate) workspaces: Vec<WorkspaceExistence>,
}

/// Reports, for each distinct requested id, whether the Workspace row exists.
pub(super) async fn workspace_existence(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<JsonBody<WorkspaceExistenceRequest>, ServiceError>,
) -> Result<Json<WorkspaceExistenceResponse>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let JsonBody(request) = body?;
    if request.workspace_ids.is_empty() || request.workspace_ids.len() > MAX_WORKSPACE_IDS {
        return Err(ServiceError::BadRequest(format!(
            "workspace_ids must hold 1 to {MAX_WORKSPACE_IDS} ids"
        )));
    }
    let mut seen = HashSet::new();
    let ids: Vec<String> = request
        .workspace_ids
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect();
    let existing: HashSet<String> = state
        .workspace_repository
        .get_workspaces(&ids)
        .await?
        .into_iter()
        .map(|workspace| workspace.id)
        .collect();
    Ok(Json(WorkspaceExistenceResponse {
        workspaces: ids
            .into_iter()
            .map(|workspace_id| WorkspaceExistence {
                exists: existing.contains(&workspace_id),
                workspace_id,
            })
            .collect(),
    }))
}
