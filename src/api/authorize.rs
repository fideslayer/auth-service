use super::state::AppState;
use crate::{auth, authorization, error::ServiceError};
use axum::{extract::State, http::HeaderMap, Json};
#[utoipa::path(post,path="/v1/authorize",tag="auth",request_body=authorization::AuthorizationRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,description="ABAC and workspace authorization decision",body=authorization::AuthorizationDecision),(status=401)))]
pub(crate) async fn authorize(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<authorization::AuthorizationRequest>,
) -> Result<Json<authorization::AuthorizationDecision>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let subject = state.authenticate(&headers).await?;
    let decision = authorization::evaluate(&subject, &request);
    if !decision.allow {
        return Ok(Json(decision));
    }
    let membership = state
        .workspace_repository
        .get_membership(&request.resource.workspace_id, &subject.user_id)
        .await?;
    let owner = membership
        .as_ref()
        .is_some_and(|m| matches!(m.role, crate::workspaces::WorkspaceRole::Owner));
    let allowed = match request.action.as_str() {
        "view" | "read" | "edit" | "write" | "run" => membership.is_some(),
        "delete" | "manage_access" => owner,
        _ => false,
    };
    Ok(Json(if allowed {
        decision
    } else {
        authorization::decision::deny("workspace_membership_denied")
    }))
}
