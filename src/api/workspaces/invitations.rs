use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use chrono::{Duration, Utc};
use serde::Deserialize;
use tracing::error;
use utoipa::ToSchema;

use crate::{
    api::{
        state::AppState,
        workspaces::helpers::{fga, principal, require_relation},
    },
    authorization::openfga,
    error::ServiceError,
    workspaces::{CreateWorkspaceInvitationInput, WorkspaceInvitation, WorkspaceRole},
};

#[derive(Deserialize, ToSchema)]
pub(crate) struct CreateInvitationRequest {
    pub(crate) email: String,
    pub(crate) role: WorkspaceRole,
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}/invitations",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[],"bearer_auth"=[])),responses((status=200,body=[WorkspaceInvitation]),(status=401)))]
pub(crate) async fn list(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<WorkspaceInvitation>>, ServiceError> {
    let user = principal(&state, &headers).await?;
    require_relation(&state, &user.user_id, &workspace_id, "owner").await?;
    Ok(Json(
        state
            .workspace_repository
            .list_invitations(&workspace_id)
            .await?,
    ))
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/invitations",tag="workspaces",params(("workspace_id"=String,Path)),request_body=CreateInvitationRequest,security(("service_key"=[],"bearer_auth"=[])),responses((status=200,body=WorkspaceInvitation),(status=401)))]
pub(crate) async fn create(
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<CreateInvitationRequest>,
) -> Result<Json<WorkspaceInvitation>, ServiceError> {
    let user = principal(&state, &headers).await?;
    require_relation(&state, &user.user_id, &workspace_id, "owner").await?;
    let email = request.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(ServiceError::BadRequest(
            "invitation email is required".into(),
        ));
    }
    Ok(Json(
        state
            .workspace_repository
            .create_invitation(CreateWorkspaceInvitationInput {
                workspace_id,
                email,
                role: request.role,
                created_by: user.user_id,
                expires_at: Utc::now() + Duration::days(7),
            })
            .await?,
    ))
}

#[utoipa::path(delete,path="/v1/workspaces/{workspace_id}/invitations/{invitation_id}",tag="workspaces",params(("workspace_id"=String,Path),("invitation_id"=String,Path)),security(("service_key"=[],"bearer_auth"=[])),responses((status=200,body=WorkspaceInvitation),(status=401),(status=404)))]
pub(crate) async fn revoke(
    State(state): State<AppState>,
    Path((workspace_id, invitation_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceInvitation>, ServiceError> {
    let user = principal(&state, &headers).await?;
    require_relation(&state, &user.user_id, &workspace_id, "owner").await?;
    let invitation = state
        .workspace_repository
        .revoke_invitation(&workspace_id, &invitation_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    Ok(Json(invitation))
}

#[utoipa::path(post,path="/v1/workspace-invitations/{invitation_id}/accept",tag="workspaces",params(("invitation_id"=String,Path)),security(("service_key"=[],"bearer_auth"=[])),responses((status=200,body=WorkspaceInvitation),(status=401),(status=403),(status=404)))]
pub(crate) async fn accept(
    State(state): State<AppState>,
    Path(invitation_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceInvitation>, ServiceError> {
    let user = principal(&state, &headers).await?;
    let email = user
        .email
        .filter(|_| user.email_verified)
        .map(|value| value.trim().to_lowercase())
        .ok_or(ServiceError::Forbidden)?;
    let invitation = state
        .workspace_repository
        .claim_invitation(&invitation_id, &email, &user.user_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let (url, store, model) = fga(&state)?;
    if let Err(cause) = openfga::write_workspace_relation(
        &state.client,
        url,
        store,
        model,
        &user.user_id,
        invitation.role.as_str(),
        &invitation.workspace_id,
    )
    .await
    {
        if let Err(cleanup) = state
            .workspace_repository
            .release_invitation_claim(&invitation_id, &email, &user.user_id)
            .await
        {
            error!(error=%cleanup, invitation_id, "invitation claim release failed after OpenFGA write failure");
        }
        return Err(cause);
    }
    let completed = state
        .workspace_repository
        .complete_invitation_claim(&invitation_id, &email, &user.user_id)
        .await;
    match completed {
        Ok(Some(invitation)) => Ok(Json(invitation)),
        Ok(None) => Err(ServiceError::NotFound),
        Err(cause) => {
            if let Err(cleanup) = openfga::delete_workspace_relation(
                &state.client,
                url,
                store,
                model,
                &user.user_id,
                invitation.role.as_str(),
                &invitation.workspace_id,
            )
            .await
            {
                error!(error=%cleanup, invitation_id, "OpenFGA compensation failed; accepting invitation requires recovery");
            }
            Err(cause)
        }
    }
}
