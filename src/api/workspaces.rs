pub(crate) mod access_grants;
mod defaults;
mod handlers;
mod helpers;
mod list;
mod memberships;
mod models;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use super::state::AppState;
use crate::{
    error::ServiceError,
    workspaces::{Workspace, WorkspaceMembership},
};

pub(crate) use models::{
    CreateWorkspaceRequest, DefaultWorkspaceResponse, UpdateWorkspaceRequest,
    UpsertMembershipRequest,
};

#[utoipa::path(get,path="/v1/workspaces",tag="workspaces",security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=[Workspace])))]
pub(crate) async fn list_workspaces(
    state: State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Workspace>>, ServiceError> {
    list::list_workspaces(state, headers).await
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace),(status=403),(status=404)))]
pub(crate) async fn get_workspace(
    state: State<AppState>,
    workspace_id: Path<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    handlers::get_workspace(state, workspace_id, headers).await
}

#[utoipa::path(post,path="/v1/workspaces",tag="workspaces",request_body=CreateWorkspaceRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace)))]
pub(crate) async fn create_workspace(
    state: State<AppState>,
    headers: HeaderMap,
    request: Json<CreateWorkspaceRequest>,
) -> Result<Json<Workspace>, ServiceError> {
    handlers::create_workspace(state, headers, request).await
}

#[utoipa::path(patch,path="/v1/workspaces/{workspace_id}",tag="workspaces",params(("workspace_id"=String,Path)),request_body=UpdateWorkspaceRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace)))]
pub(crate) async fn update_workspace(
    state: State<AppState>,
    workspace_id: Path<String>,
    headers: HeaderMap,
    request: Json<UpdateWorkspaceRequest>,
) -> Result<Json<Workspace>, ServiceError> {
    handlers::update_workspace(state, workspace_id, headers, request).await
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/archive",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=Workspace)))]
pub(crate) async fn archive_workspace(
    state: State<AppState>,
    workspace_id: Path<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    handlers::archive_workspace(state, workspace_id, headers).await
}

#[utoipa::path(post,path="/v1/workspaces/default",tag="workspaces",security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=DefaultWorkspaceResponse)))]
pub(crate) async fn provision_default_workspace(
    state: State<AppState>,
    headers: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    defaults::provision_default_workspace(state, headers).await
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}/access-grants",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=access_grants::WorkspaceAccessGrantsResponse)))]
pub(crate) async fn list_access_grants(
    state: State<AppState>,
    workspace_id: Path<String>,
    headers: HeaderMap,
) -> Result<Json<access_grants::WorkspaceAccessGrantsResponse>, ServiceError> {
    access_grants::list_access_grants(state, workspace_id, headers).await
}

#[utoipa::path(put,path="/v1/workspaces/{workspace_id}/access-grants/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),request_body=access_grants::UpsertWorkspaceAccessGrantRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=access_grants::WorkspaceAccessGrant)))]
pub(crate) async fn replace_access_grant(
    state: State<AppState>,
    ids: Path<(String, String)>,
    headers: HeaderMap,
    request: Json<access_grants::UpsertWorkspaceAccessGrantRequest>,
) -> Result<Json<access_grants::WorkspaceAccessGrant>, ServiceError> {
    access_grants::replace_access_grant(state, ids, headers, request).await
}

#[utoipa::path(delete,path="/v1/workspaces/{workspace_id}/access-grants/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=access_grants::WorkspaceAccessGrant)))]
pub(crate) async fn delete_access_grant(
    state: State<AppState>,
    ids: Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<access_grants::WorkspaceAccessGrant>, ServiceError> {
    access_grants::delete_access_grant(state, ids, headers).await
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}/memberships",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=[WorkspaceMembership])))]
pub(crate) async fn list_memberships(
    state: State<AppState>,
    workspace_id: Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<WorkspaceMembership>>, ServiceError> {
    memberships::list_memberships(state, workspace_id, headers).await
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/memberships",tag="workspaces",params(("workspace_id"=String,Path)),request_body=UpsertMembershipRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=WorkspaceMembership)))]
pub(crate) async fn create_membership(
    state: State<AppState>,
    workspace_id: Path<String>,
    headers: HeaderMap,
    request: Json<UpsertMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    memberships::create_membership(state, workspace_id, headers, request).await
}

#[utoipa::path(patch,path="/v1/workspaces/{workspace_id}/memberships/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),request_body=UpsertMembershipRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=WorkspaceMembership)))]
pub(crate) async fn update_membership(
    state: State<AppState>,
    ids: Path<(String, String)>,
    headers: HeaderMap,
    request: Json<UpsertMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    memberships::update_membership(state, ids, headers, request).await
}

#[utoipa::path(delete,path="/v1/workspaces/{workspace_id}/memberships/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200,body=WorkspaceMembership)))]
pub(crate) async fn delete_membership(
    state: State<AppState>,
    ids: Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    memberships::delete_membership(state, ids, headers).await
}
