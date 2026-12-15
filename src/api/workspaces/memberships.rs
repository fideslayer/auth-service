use crate::{
    api::{
        state::AppState,
        workspaces::{
            helpers::{memberships, principal, require_relation},
            models::{
                CreateMembershipRequest, CreateMembershipResponse, InvitationResponse,
                UpdateMembershipRequest,
            },
        },
    },
    error::ServiceError,
    workspaces::{
        invitations::normalize_email, WorkspaceInvitation, WorkspaceMembership, WorkspaceRole,
    },
};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
async fn prevent_last_owner_change(
    s: &AppState,
    w: &str,
    u: &str,
    current: WorkspaceRole,
) -> Result<(), ServiceError> {
    if current == WorkspaceRole::Owner
        && s.workspace_repository
            .list_memberships(w)
            .await?
            .into_iter()
            .filter(|m| m.role == WorkspaceRole::Owner)
            .count()
            <= 1
    {
        return Err(ServiceError::Conflict(
            "a workspace must retain at least one owner".into(),
        ));
    }
    let _ = u;
    Ok(())
}
pub(crate) async fn list_memberships(
    State(s): State<AppState>,
    Path(w): Path<String>,
    h: HeaderMap,
) -> Result<Json<Vec<WorkspaceMembership>>, ServiceError> {
    let p = principal(&s, &h).await?;
    require_relation(&s, &p.user_id, &w, "owner").await?;
    Ok(Json(memberships(&s, &w).await?))
}
pub(crate) async fn create_membership(
    State(s): State<AppState>,
    Path(w): Path<String>,
    h: HeaderMap,
    Json(r): Json<CreateMembershipRequest>,
) -> Result<Json<CreateMembershipResponse>, ServiceError> {
    let p = principal(&s, &h).await?;
    require_relation(&s, &p.user_id, &w, "owner").await?;
    let user_id = r.user_id.filter(|id| !id.trim().is_empty());
    let email = r.email.filter(|email| !email.trim().is_empty());
    match (user_id, email) {
        (Some(user_id), None) => {
            let membership = s
                .workspace_repository
                .upsert_membership(WorkspaceMembership {
                    workspace_id: w,
                    user_id,
                    role: r.role,
                })
                .await?;
            Ok(Json(CreateMembershipResponse::Membership(membership)))
        }
        (None, Some(raw_email)) => {
            let email = normalize_email(&raw_email).ok_or_else(|| {
                ServiceError::BadRequest("membership email must be a valid email address".into())
            })?;
            s.workspace_repository
                .upsert_invitation(WorkspaceInvitation {
                    workspace_id: w.clone(),
                    email: email.clone(),
                    role: r.role,
                    invited_by: p.user_id,
                })
                .await?;
            Ok(Json(CreateMembershipResponse::Invitation(
                InvitationResponse {
                    workspace_id: w,
                    email,
                    role: r.role,
                    status: "pending".into(),
                },
            )))
        }
        _ => Err(ServiceError::BadRequest(
            "exactly one of user_id or email is required".into(),
        )),
    }
}
pub(crate) async fn update_membership(
    State(s): State<AppState>,
    Path((w, u)): Path<(String, String)>,
    h: HeaderMap,
    Json(r): Json<UpdateMembershipRequest>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let p = principal(&s, &h).await?;
    require_relation(&s, &p.user_id, &w, "owner").await?;
    let c = s
        .workspace_repository
        .get_membership(&w, &u)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if c.role != r.role {
        prevent_last_owner_change(&s, &w, &u, c.role).await?;
    }
    Ok(Json(
        s.workspace_repository
            .update_membership(&w, &u, r.role)
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
pub(crate) async fn delete_membership(
    State(s): State<AppState>,
    Path((w, u)): Path<(String, String)>,
    h: HeaderMap,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let p = principal(&s, &h).await?;
    require_relation(&s, &p.user_id, &w, "owner").await?;
    let c = s
        .workspace_repository
        .get_membership(&w, &u)
        .await?
        .ok_or(ServiceError::NotFound)?;
    prevent_last_owner_change(&s, &w, &u, c.role).await?;
    Ok(Json(
        s.workspace_repository
            .delete_membership(&w, &u)
            .await?
            .ok_or(ServiceError::NotFound)?,
    ))
}
