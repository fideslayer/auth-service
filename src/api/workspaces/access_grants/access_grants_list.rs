use std::collections::BTreeMap;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use crate::{
    api::{
        state::AppState,
        workspaces::{
            access_grants::{
                WorkspaceAccessGrant, WorkspaceAccessGrantsResponse, WorkspacePermission,
            },
            helpers::{fga, principal, require_relation},
        },
    },
    authorization::openfga,
    error::ServiceError,
};

const ASSIGNABLE_RELATIONS: [&str; 4] = ["owner", "manage_access", "edit", "view"];

pub(crate) async fn list_access_grants(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceAccessGrantsResponse>, ServiceError> {
    let authenticated = principal(&state, &headers).await?;
    require_relation(
        &state,
        &authenticated.user_id,
        &workspace_id,
        "manage_access",
    )
    .await?;
    let (api_url, store_id, model_id) = fga(&state)?;
    let relationships = openfga::list_workspace_relationships(
        &state.client,
        api_url,
        store_id,
        model_id,
        &workspace_id,
        &ASSIGNABLE_RELATIONS,
    )
    .await?;
    let mut grants = BTreeMap::<String, Vec<WorkspacePermission>>::new();
    for (user_id, relation) in relationships {
        let permission = match relation.as_str() {
            "manage_access" | "owner" => WorkspacePermission::ManageAccess,
            "edit" => WorkspacePermission::Edit,
            "view" => WorkspacePermission::View,
            _ => continue,
        };
        grants.entry(user_id).or_default().push(permission);
    }
    Ok(Json(WorkspaceAccessGrantsResponse {
        grants: grants
            .into_iter()
            .map(|(user_id, mut permissions)| {
                permissions.sort();
                permissions.dedup();
                WorkspaceAccessGrant {
                    workspace_id: workspace_id.clone(),
                    user_id,
                    permissions,
                }
            })
            .collect(),
    }))
}
