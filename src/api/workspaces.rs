mod core;
mod memberships;
mod service_action;
mod service_existence;

use axum::{extract::State, http::HeaderMap, Json};

use super::{
    json_body::{JsonBody, PathParam},
    state::AppState,
};
use crate::{
    error::{ErrorResponse, ServiceError},
    workspaces::{Workspace, WorkspaceMembership},
};

pub(crate) use core::models::{
    CreateMembershipRequest, CreateMembershipResponse, CreateWorkspaceRequest,
    DefaultWorkspaceResponse, InvitationResponse, SetRegistryUrlRequest, UpdateMembershipRequest,
    UpdateWorkspaceRequest,
};
pub(crate) use service_action::{CheckWorkspaceActionRequest, WorkspaceActionDecision};
pub(crate) use service_existence::{
    WorkspaceExistence, WorkspaceExistenceRequest, WorkspaceExistenceResponse,
};

#[utoipa::path(get,path="/v1/workspaces",tag="workspaces",security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=[Workspace])))]
pub(crate) async fn list_workspaces(
    state: State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Workspace>>, ServiceError> {
    core::list::list_workspaces(state, headers).await
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=Workspace),(status=403, description = "Caller lacks access to this workspace"),(status=404, description = "Requested resource not found")))]
pub(crate) async fn get_workspace(
    state: State<AppState>,
    workspace_id: PathParam<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    core::handlers::get_workspace(state, workspace_id, headers).await
}

#[utoipa::path(post,path="/v1/workspaces",tag="workspaces",request_body=CreateWorkspaceRequest,security(("bearer_auth"=[]),("bearer_auth"=[],"service_key"=[])),responses((status=200, description = "Successful response", body=Workspace),(status=400, description = "Malformed body, or workspace name is required", body=ErrorResponse),(status=401, description = "Missing, expired or invalid bearer token", body=ErrorResponse),(status=403, description = "account suspended, or service key required for a machine token", body=ErrorResponse),(status=413, description = "Request body too large", body=ErrorResponse),(status=415, description = "Body is not Content-Type: application/json", body=ErrorResponse),(status=422, description = "Body does not match CreateWorkspaceRequest", body=ErrorResponse)))]
pub(crate) async fn create_workspace(
    state: State<AppState>,
    headers: HeaderMap,
    request: Result<JsonBody<CreateWorkspaceRequest>, ServiceError>,
) -> Result<Json<Workspace>, ServiceError> {
    core::handlers::create_workspace(state, headers, request).await
}

#[utoipa::path(patch,path="/v1/workspaces/{workspace_id}",tag="workspaces",params(("workspace_id"=String,Path)),request_body=UpdateWorkspaceRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=Workspace)))]
pub(crate) async fn update_workspace(
    state: State<AppState>,
    workspace_id: PathParam<String>,
    headers: HeaderMap,
    request: Result<JsonBody<UpdateWorkspaceRequest>, ServiceError>,
) -> Result<Json<Workspace>, ServiceError> {
    core::handlers::update_workspace(state, workspace_id, headers, request).await
}

#[utoipa::path(put,path="/v1/workspaces/{workspace_id}/registry-url",tag="workspaces",params(("workspace_id"=String,Path)),request_body=SetRegistryUrlRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=Workspace),(status=400, description = "registry_url must be an absolute https URL"),(status=403, description = "Caller is not an owner of this workspace"),(status=404, description = "Requested resource not found")))]
pub(crate) async fn set_registry_url(
    state: State<AppState>,
    workspace_id: PathParam<String>,
    headers: HeaderMap,
    request: Result<JsonBody<SetRegistryUrlRequest>, ServiceError>,
) -> Result<Json<Workspace>, ServiceError> {
    core::handlers::set_registry_url(state, workspace_id, headers, request).await
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/archive",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=Workspace),(status=409,description="The caller would have no active Workspace remaining")))]
pub(crate) async fn archive_workspace(
    state: State<AppState>,
    workspace_id: PathParam<String>,
    headers: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    core::handlers::archive_workspace(state, workspace_id, headers).await
}

#[utoipa::path(post,path="/v1/workspaces/default",tag="workspaces",security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=DefaultWorkspaceResponse)))]
pub(crate) async fn provision_default_workspace(
    state: State<AppState>,
    headers: HeaderMap,
) -> Result<Json<DefaultWorkspaceResponse>, ServiceError> {
    core::defaults::provision_default_workspace(state, headers).await
}

#[utoipa::path(get,path="/v1/workspaces/{workspace_id}/memberships",tag="workspaces",params(("workspace_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=[WorkspaceMembership])))]
pub(crate) async fn list_memberships(
    state: State<AppState>,
    workspace_id: PathParam<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<WorkspaceMembership>>, ServiceError> {
    memberships::list_memberships(state, workspace_id, headers).await
}

#[utoipa::path(post,path="/v1/workspaces/{workspace_id}/memberships",tag="workspaces",params(("workspace_id"=String,Path)),request_body=CreateMembershipRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Membership added when user_id is sent, or a pending invitation when email is sent", body=CreateMembershipResponse),(status=400, description = "Exactly one of user_id or email is required, and email must be valid"),(status=403, description = "Caller is not an owner of this workspace")))]
pub(crate) async fn create_membership(
    state: State<AppState>,
    workspace_id: PathParam<String>,
    headers: HeaderMap,
    request: Result<JsonBody<CreateMembershipRequest>, ServiceError>,
) -> Result<Json<CreateMembershipResponse>, ServiceError> {
    memberships::create_membership(state, workspace_id, headers, request).await
}

#[utoipa::path(patch,path="/v1/workspaces/{workspace_id}/memberships/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),request_body=UpdateMembershipRequest,security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=WorkspaceMembership)))]
pub(crate) async fn update_membership(
    state: State<AppState>,
    ids: PathParam<(String, String)>,
    headers: HeaderMap,
    request: Result<JsonBody<UpdateMembershipRequest>, ServiceError>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    memberships::update_membership(state, ids, headers, request).await
}

#[utoipa::path(delete,path="/v1/workspaces/{workspace_id}/memberships/{user_id}",tag="workspaces",params(("workspace_id"=String,Path),("user_id"=String,Path)),security(("service_key"=[]),("bearer_auth"=[])),responses((status=200, description = "Successful response", body=WorkspaceMembership)))]
pub(crate) async fn delete_membership(
    state: State<AppState>,
    ids: PathParam<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    memberships::delete_membership(state, ids, headers).await
}

#[utoipa::path(post,path="/v1/service/workspace-actions/check",tag="workspaces",request_body=CheckWorkspaceActionRequest,security(("service_key"=[])),responses((status=200, description = "Successful response", body=WorkspaceActionDecision),(status=401, description = "Missing or invalid credentials")))]
pub(crate) async fn check_workspace_action(
    state: State<AppState>,
    headers: HeaderMap,
    request: Result<JsonBody<CheckWorkspaceActionRequest>, ServiceError>,
) -> Result<Json<WorkspaceActionDecision>, ServiceError> {
    service_action::check_workspace_action(state, headers, request).await
}

#[utoipa::path(post,path="/v1/service/workspaces/existence",tag="workspaces",request_body=WorkspaceExistenceRequest,security(("service_key"=[])),responses((status=200, description = "Successful response", body=WorkspaceExistenceResponse),(status=400, description = "No ids, or more than 500"),(status=401, description = "Missing or invalid credentials")))]
pub(crate) async fn workspace_existence(
    state: State<AppState>,
    headers: HeaderMap,
    request: Result<JsonBody<WorkspaceExistenceRequest>, ServiceError>,
) -> Result<Json<WorkspaceExistenceResponse>, ServiceError> {
    service_existence::workspace_existence(state, headers, request).await
}
