use super::state::AppState;
use crate::api::json_body::JsonBody;
use crate::{auth, authorization, error::ServiceError};
use axum::{extract::State, http::HeaderMap, Json};
#[utoipa::path(post,path="/v1/authorize",tag="auth",request_body=authorization::AuthorizationRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,description="ABAC and workspace authorization decision",body=authorization::AuthorizationDecision),(status=401, description = "Missing or invalid credentials")))]
pub(crate) async fn authorize(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<JsonBody<authorization::AuthorizationRequest>, ServiceError>,
) -> Result<Json<authorization::AuthorizationDecision>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let subject = state.authenticate(&headers).await?;
    let JsonBody(request) = body?;
    let mut decision = authorization::evaluate(&subject, &request);
    if decision.allow {
        let membership = state
            .workspace_repository
            .get_membership(&request.resource.workspace_id, &subject.user_id)
            .await?;
        let allowed = match state
            .workspace_repository
            .get_member_access(&request.resource.workspace_id, &subject.user_id)
            .await?
        {
            Some(access) => {
                let sole_member = access.mode
                    == crate::authorization::grant_rules::PermissionsMode::Custom
                    && state
                        .workspace_repository
                        .count_memberships(&request.resource.workspace_id)
                        .await?
                        == 1;
                authorization::workspace_action_allowed(
                    membership.as_ref(),
                    &access,
                    sole_member,
                    request.action,
                    Some(&request.resource),
                )
            }
            None => false,
        };
        if !allowed {
            decision = authorization::decision::deny("workspace_membership_denied");
        }
    }
    decision.client_id = subject.client_id;
    decision.credential_type = subject.credential_type;
    decision.user_id = Some(subject.user_id);
    Ok(Json(decision))
}
