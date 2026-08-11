use super::state::AppState;
use crate::{
    auth,
    authorization::openfga,
    error::ServiceError,
    workspaces::{
        CreateWorkspaceInput, ProvisionedWorkspace, UpdateWorkspaceInput, Workspace,
        WorkspaceMembership, WorkspaceRole,
    },
};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};
use tracing::error;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct CreateWorkspaceRequest {
    pub(crate) name: String,
}
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpdateWorkspaceRequest {
    pub(crate) name: String,
}
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct UpsertMembershipRequest {
    pub(crate) user_id: String,
    pub(crate) role: WorkspaceRole,
}
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct DefaultWorkspaceResponse {
    pub(crate) workspace: Workspace,
    pub(crate) created: bool,
}

fn name(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() {
        Err(ServiceError::BadRequest(
            "workspace name is required".into(),
        ))
    } else {
        Ok(value.into())
    }
}
fn fga(state: &AppState) -> Result<(&str, &str, &str), ServiceError> {
    match (
        state.settings.openfga_api_url.as_deref(),
        state.settings.openfga_store_id.as_deref(),
        state.settings.openfga_authorization_model_id.as_deref(),
    ) {
        (Some(a), Some(s), Some(m)) => Ok((a, s, m)),
        _ => Err(ServiceError::Configuration(
            "OpenFGA is required for workspace authorization".into(),
        )),
    }
}
async fn principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<crate::auth::AuthenticatedPrincipal, ServiceError> {
    auth::require_service_key(headers, &state.settings)?;
    state.authenticate(headers).await
}
async fn require_relation(
    state: &AppState,
    user: &str,
    id: &str,
    relation: &str,
) -> Result<Workspace, ServiceError> {
    let workspace = state
        .workspace_repository
        .get_workspace(id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if workspace.archived_at.is_some() {
        return Err(ServiceError::NotFound);
    }
    let (a, s, m) = fga(state)?;
    if !openfga::check_workspace_relation(&state.client, a, s, m, user, relation, id).await? {
        return Err(ServiceError::Forbidden);
    }
    Ok(workspace)
}
async fn memberships(
    state: &AppState,
    workspace_id: &str,
) -> Result<Vec<WorkspaceMembership>, ServiceError> {
    let (a, s, m) = fga(state)?;
    openfga::list_workspace_memberships(&state.client, a, s, m, workspace_id)
        .await
        .map(|tuples| {
            tuples
                .into_iter()
                .map(|(user, role)| WorkspaceMembership {
                    workspace_id: workspace_id.into(),
                    user_id: user,
                    role: if role == "owner" {
                        WorkspaceRole::Owner
                    } else {
                        WorkspaceRole::Member
                    },
                })
                .collect()
        })
}
async fn prevent_last_owner_change(
    state: &AppState,
    workspace_id: &str,
    user_id: &str,
    current_role: WorkspaceRole,
) -> Result<(), ServiceError> {
    if current_role != WorkspaceRole::Owner {
        return Ok(());
    }
    let owners = memberships(state, workspace_id)
        .await?
        .into_iter()
        .filter(|m| m.role == WorkspaceRole::Owner)
        .collect::<Vec<_>>();
    if owners.iter().any(|m| m.user_id == user_id) && owners.len() <= 1 {
        return Err(ServiceError::Conflict(
            "a workspace must retain at least one owner".into(),
        ));
    }
    Ok(())
}

#[utoipa::path(get,path="/v1/workspaces",tag="workspaces",security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=[Workspace])))]
pub(crate) async fn list_workspaces(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Workspace>>, ServiceError> {
    let p = principal(&state, &headers).await?;
    let (a, s, m) = fga(&state)?;
    let ids = openfga::list_workspace_objects(&state.client, a, s, m, &p.user_id).await?;
    Ok(Json(
        state
            .workspace_repository
            .get_workspaces(&ids)
            .await?
            .into_iter()
            .filter(|w| w.archived_at.is_none())
            .collect(),
    ))
}
#[utoipa::path(get,path="/v1/workspaces/{workspace_id}",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace),(status=403),(status=404)))]
pub(crate) async fn get_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    let p = principal(&state, &headers).await?;
    Ok(Json(
        require_relation(&state, &p.user_id, &id, "member").await?,
    ))
}
#[utoipa::path(post,path="/v1/workspaces",tag="workspaces",request_body=CreateWorkspaceRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace)))]
pub(crate) async fn create_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateWorkspaceRequest>,
) -> Result<Json<Workspace>, ServiceError> {
    let p = principal(&state, &headers).await?;
    let (a, s, m) = fga(&state)?;
    let workspace = state
        .workspace_repository
        .create_workspace(CreateWorkspaceInput {
            name: name(&request.name)?,
            created_by: p.user_id.clone(),
        })
        .await?;
    if let Err(cause) = openfga::write_workspace_relation(
        &state.client,
        a,
        s,
        m,
        &p.user_id,
        "owner",
        &workspace.id,
    )
    .await
    {
        if let Err(cleanup) = state
            .workspace_repository
            .delete_workspace(&workspace.id)
            .await
        {
            error!(error=%cleanup,workspace_id=%workspace.id,"workspace metadata compensation failed after OpenFGA write failure");
        }
        return Err(cause);
    }
    Ok(Json(workspace))
}
#[utoipa::path(patch,path="/v1/workspaces/{workspace_id}",tag="workspaces",params(("workspace_id"=String,Path)),request_body=UpdateWorkspaceRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace)))]
pub(crate) async fn update_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateWorkspaceRequest>,
) -> Result<Json<Workspace>, ServiceError> {
    let p = principal(&state, &headers).await?;
    require_relation(&state, &p.user_id, &id, "owner").await?;
    Ok(Json(
        state
            .workspace_repository
            .update_workspace(
                &id,
                UpdateWorkspaceInput {
                    name: name(&request.name)?,
                },
            )
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/archive",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace)))]
pub(crate) async fn archive_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    let p = principal(&state, &headers).await?;
    require_relation(&state, &p.user_id, &id, "owner").await?;
    Ok(Json(
        state
            .workspace_repository
            .archive_workspace(&id)
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
#[utoipa::path(post,path="/v1/workspaces/default",tag="workspaces",security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=DefaultWorkspaceResponse)))]
pub(crate) async fn provision_default_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    let p = principal(&state, &headers).await?;
    let (a, s, m) = fga(&state)?;
    let ProvisionedWorkspace { workspace, created } = state
        .workspace_repository
        .provision_default_workspace(CreateWorkspaceInput {
            name: "My workspace".into(),
            created_by: p.user_id.clone(),
        })
        .await?;
    openfga::write_workspace_relation(&state.client, a, s, m, &p.user_id, "owner", &workspace.id)
        .await?;
    Ok(Json(DefaultWorkspaceResponse { workspace, created }))
}
#[utoipa::path(get,path="/v1/workspaces/{workspace_id}/memberships",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=[WorkspaceMembership])))]
pub(crate) async fn list_memberships(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<WorkspaceMembership>>, ServiceError> {
    let p = principal(&state, &headers).await?;
    require_relation(&state, &p.user_id, &id, "owner").await?;
    Ok(Json(memberships(&state, &id).await?))
}
#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/memberships",tag="workspaces",params(("workspace_id"=String,Path)),request_body=UpsertMembershipRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=WorkspaceMembership)))]
pub(crate) async fn create_membership(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpsertMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let p = principal(&state, &headers).await?;
    require_relation(&state, &p.user_id, &id, "owner").await?;
    if request.user_id.trim().is_empty() {
        return Err(ServiceError::BadRequest(
            "membership user_id is required".into(),
        ));
    };
    let (a, s, m) = fga(&state)?;
    openfga::write_workspace_relation(
        &state.client,
        a,
        s,
        m,
        &request.user_id,
        request.role.as_str(),
        &id,
    )
    .await?;
    Ok(Json(WorkspaceMembership {
        workspace_id: id,
        user_id: request.user_id,
        role: request.role,
    }))
}
#[utoipa::path(patch,path="/v1/workspaces/{workspace_id}/memberships/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),request_body=UpsertMembershipRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=WorkspaceMembership)))]
pub(crate) async fn update_membership(
    State(state): State<AppState>,
    Path((id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<UpsertMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let p = principal(&state, &headers).await?;
    require_relation(&state, &p.user_id, &id, "owner").await?;
    let current = memberships(&state, &id)
        .await?
        .into_iter()
        .find(|m| m.user_id == user_id)
        .ok_or(ServiceError::NotFound)?;
    if current.role != request.role {
        prevent_last_owner_change(&state, &id, &user_id, current.role).await?;
        let (a, s, m) = fga(&state)?;
        openfga::replace_workspace_relation(
            &state.client,
            a,
            s,
            m,
            &user_id,
            current.role.as_str(),
            request.role.as_str(),
            &id,
        )
        .await?;
    }
    Ok(Json(WorkspaceMembership {
        workspace_id: id,
        user_id,
        role: request.role,
    }))
}
#[utoipa::path(delete,path="/v1/workspaces/{workspace_id}/memberships/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=WorkspaceMembership)))]
pub(crate) async fn delete_membership(
    State(state): State<AppState>,
    Path((id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let p = principal(&state, &headers).await?;
    require_relation(&state, &p.user_id, &id, "owner").await?;
    let current = memberships(&state, &id)
        .await?
        .into_iter()
        .find(|m| m.user_id == user_id)
        .ok_or(ServiceError::NotFound)?;
    prevent_last_owner_change(&state, &id, &user_id, current.role).await?;
    let (a, s, m) = fga(&state)?;
    openfga::delete_workspace_relation(
        &state.client,
        a,
        s,
        m,
        &user_id,
        current.role.as_str(),
        &id,
    )
    .await?;
    Ok(Json(current))
}
