use crate::{
    api::{
        json_body::{JsonBody, PathParam},
        state::AppState,
        workspaces::core::{
            helpers::{name, principal, registry_url, require_relation, user_principal},
            models::{CreateWorkspaceRequest, SetRegistryUrlRequest, UpdateWorkspaceRequest},
        },
    },
    auth::{self, AccountStatus, CredentialType},
    error::ServiceError,
    workspaces::{
        ensure_workspace_membership::active_workspace_ids, CreateWorkspaceInput,
        UpdateWorkspaceInput, Workspace,
    },
};
use axum::{extract::State, http::HeaderMap, Json};
pub(crate) async fn get_workspace(
    State(s): State<AppState>,
    PathParam(id): PathParam<String>,
    h: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    let p = user_principal(&s, &h).await?;
    Ok(Json(require_relation(&s, &p.user_id, &id, "member").await?))
}
pub(crate) async fn create_workspace(
    State(s): State<AppState>,
    h: HeaderMap,
    body: Result<JsonBody<CreateWorkspaceRequest>, ServiceError>,
) -> Result<Json<Workspace>, ServiceError> {
    let p = user_principal(&s, &h).await?;
    // The service key no longer gates this route, so refuse a suspended account here.
    if p.account_status != AccountStatus::Active {
        return Err(ServiceError::AccountSuspended);
    }
    // A machine token gets no workspace of its own unless a service with the key creates it.
    if p.credential_type == Some(CredentialType::ApiToken)
        && auth::require_service_key(&h, &s.settings).is_err()
    {
        return Err(ServiceError::ServiceKeyRequired);
    }
    // Read the body after the caller checks, so a refused caller learns why first.
    let JsonBody(r) = body?;
    Ok(Json(
        s.workspace_repository
            .create_workspace(CreateWorkspaceInput {
                name: name(&r.name)?,
                created_by: p.user_id,
            })
            .await?,
    ))
}
pub(crate) async fn update_workspace(
    State(s): State<AppState>,
    PathParam(id): PathParam<String>,
    h: HeaderMap,
    body: Result<JsonBody<UpdateWorkspaceRequest>, ServiceError>,
) -> Result<Json<Workspace>, ServiceError> {
    let p = principal(&s, &h).await?;
    let JsonBody(r) = body?;
    require_relation(&s, &p.user_id, &id, "owner").await?;
    Ok(Json(
        s.workspace_repository
            .update_workspace(
                &id,
                UpdateWorkspaceInput {
                    name: name(&r.name)?,
                },
            )
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
pub(crate) async fn set_registry_url(
    State(s): State<AppState>,
    PathParam(id): PathParam<String>,
    h: HeaderMap,
    body: Result<JsonBody<SetRegistryUrlRequest>, ServiceError>,
) -> Result<Json<Workspace>, ServiceError> {
    let p = user_principal(&s, &h).await?;
    let JsonBody(r) = body?;
    require_relation(&s, &p.user_id, &id, "owner").await?;
    Ok(Json(
        s.workspace_repository
            .set_registry_url(&id, registry_url(r.registry_url)?)
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}

pub(crate) async fn archive_workspace(
    State(s): State<AppState>,
    PathParam(id): PathParam<String>,
    h: HeaderMap,
) -> Result<Json<Workspace>, ServiceError> {
    let p = principal(&s, &h).await?;
    require_relation(&s, &p.user_id, &id, "owner").await?;
    if active_workspace_ids(&s.workspace_repository, &p.user_id)
        .await?
        .len()
        <= 1
    {
        return Err(ServiceError::Conflict(
            "a user must retain at least one active workspace".into(),
        ));
    }
    Ok(Json(
        s.workspace_repository
            .archive_workspace(&id)
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
