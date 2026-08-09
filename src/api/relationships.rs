use axum::{extract::State, http::HeaderMap, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::state::AppState;
use crate::{
    auth,
    authorization::{self, openfga, AuthorizationRequest, RequestContext, ResourceAttributes},
    error::ServiceError,
};

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct CreateOwnerRelationshipRequest {
    pub(crate) resource_type: String,
    pub(crate) resource_id: String,
    pub(crate) workspace_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct RelationshipWriteResponse {
    pub(crate) created: bool,
}

#[utoipa::path(
    post,
    path = "/v1/resources/owner",
    tag = "auth",
    request_body = CreateOwnerRelationshipRequest,
    security(("service_key" = []), ("bearer_auth" = [])),
    responses((status = 200, body = RelationshipWriteResponse), (status = 401))
)]
pub(crate) async fn create_owner_relationship(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateOwnerRelationshipRequest>,
) -> Result<Json<RelationshipWriteResponse>, ServiceError> {
    auth::require_service_key(&headers, &state.settings)?;
    let principal =
        auth::verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?;
    let decision = authorization::evaluate(
        &principal,
        &AuthorizationRequest {
            action: "manage_access".to_string(),
            resource: ResourceAttributes {
                resource_type: request.resource_type.clone(),
                resource_id: request.resource_id.clone(),
                workspace_id: request.workspace_id.clone(),
                classification: None,
                environment: None,
            },
            context: RequestContext::default(),
        },
    );
    if !decision.allow {
        return Err(ServiceError::Unauthorized);
    }
    let (Some(api_url), Some(store_id), Some(model_id)) = (
        state.settings.openfga_api_url.as_deref(),
        state.settings.openfga_store_id.as_deref(),
        state.settings.openfga_authorization_model_id.as_deref(),
    ) else {
        return Err(ServiceError::Configuration(
            "OpenFGA is not configured".to_string(),
        ));
    };
    openfga::write_owner(
        &state.client,
        api_url,
        store_id,
        model_id,
        &principal.user_id,
        &request.resource_type,
        &request.resource_id,
    )
    .await?;
    Ok(Json(RelationshipWriteResponse { created: true }))
}
