use crate::api::json_body::{JsonBody, PathParam};
use crate::{
    api::{
        state::AppState,
        workspaces::core::{
            helpers::{memberships, prevent_last_owner_change, principal, require_relation},
            models::{
                CreateMembershipRequest, CreateMembershipResponse, InvitationResponse,
                UpdateMembershipRequest,
            },
        },
    },
    error::ServiceError,
    invitation_email::{send, EmailDelivery, Invite},
    workspaces::{
        invitations::{invitation_expiry, normalize_email},
        WorkspaceInvitation, WorkspaceMembership,
    },
};
use axum::{extract::State, http::HeaderMap, Json};
pub(crate) async fn list_memberships(
    State(s): State<AppState>,
    PathParam(w): PathParam<String>,
    h: HeaderMap,
) -> Result<Json<Vec<WorkspaceMembership>>, ServiceError> {
    let p = principal(&s, &h).await?;
    require_relation(&s, &p.user_id, &w, "owner").await?;
    Ok(Json(memberships(&s, &w).await?))
}
pub(crate) async fn create_membership(
    State(s): State<AppState>,
    PathParam(w): PathParam<String>,
    h: HeaderMap,
    body: Result<JsonBody<CreateMembershipRequest>, ServiceError>,
) -> Result<Json<CreateMembershipResponse>, ServiceError> {
    let p = principal(&s, &h).await?;
    let JsonBody(r) = body?;
    let workspace = require_relation(&s, &p.user_id, &w, "owner").await?;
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
            let expires_at = invitation_expiry(jiff::Timestamp::now());
            let inserted = s
                .workspace_repository
                .upsert_invitation(WorkspaceInvitation {
                    workspace_id: w.clone(),
                    email: email.clone(),
                    role: r.role,
                    invited_by: p.user_id,
                    expires_at,
                })
                .await?;
            // Only a new invitation sends mail; a re-invite updates the row silently.
            let email_delivery = if inserted {
                let invite = Invite {
                    to: &email,
                    workspace_name: &workspace.name,
                    inviter: p.email.as_deref(),
                    role: r.role.as_str(),
                };
                send(&s.client, &s.settings.invite_email, &invite).await
            } else {
                EmailDelivery::Skipped
            };
            Ok(Json(CreateMembershipResponse::Invitation(
                InvitationResponse {
                    workspace_id: w,
                    email,
                    role: r.role,
                    status: "pending".into(),
                    expires_at,
                    email_delivery,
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
    PathParam((w, u)): PathParam<(String, String)>,
    h: HeaderMap,
    body: Result<JsonBody<UpdateMembershipRequest>, ServiceError>,
) -> Result<Json<WorkspaceMembership>, ServiceError> {
    let p = principal(&s, &h).await?;
    let JsonBody(r) = body?;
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
    PathParam((w, u)): PathParam<(String, String)>,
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
