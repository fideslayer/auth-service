//! Owner route that sets a `custom` member back to full access.

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
};

use super::owner;
use crate::{
    api::{json_body::PathParam, state::AppState},
    error::ServiceError,
};

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/members/{user_id}/reset-access",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),security(("bearer_auth"=[])),responses((status=204, description = "Member set to default_full; its person rows removed"),(status=403, description = "Caller is not an owner of this workspace"),(status=404, description = "Workspace or member not found")))]
pub(crate) async fn reset_member_access(
    State(s): State<AppState>,
    PathParam((workspace_id, user_id)): PathParam<(String, String)>,
    h: HeaderMap,
) -> Result<StatusCode, ServiceError> {
    let actor = owner(&s, &h, &workspace_id).await?;
    if !s
        .workspace_repository
        .reset_member_access(&workspace_id, &user_id)
        .await?
    {
        return Err(ServiceError::NotFound);
    }
    tracing::info!(workspace_id = %workspace_id, user_id = %user_id, reset_by = %actor, "member access reset to default_full");
    Ok(StatusCode::NO_CONTENT)
}
