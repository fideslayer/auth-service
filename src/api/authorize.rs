use super::state::AppState;
use crate::{auth, authorization, error::ServiceError};
use axum::{extract::State, http::HeaderMap, Json};
#[utoipa::path(post,path="/v1/authorize",tag="auth",request_body=authorization::AuthorizationRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,description="ABAC and workspace authorization decision",body=authorization::AuthorizationDecision),(status=401, description = "Missing or invalid credentials")))]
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
    let access = state
        .workspace_repository
        .get_member_access(&request.resource.workspace_id, &subject.user_id)
        .await?;
    let sole_member = state
        .workspace_repository
        .list_memberships(&request.resource.workspace_id)
        .await?
        .len()
        == 1;
    let allowed = authorization::workspace_action_allowed(
        membership.as_ref(),
        &access,
        sole_member,
        request.action,
        Some(&request.resource),
    );
    Ok(Json(if allowed {
        decision
    } else {
        authorization::decision::deny("workspace_membership_denied")
    }))
}
