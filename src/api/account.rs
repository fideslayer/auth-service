use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
};

use super::{account_idp::delete_idp_user, state::AppState};
use crate::{
    auth::require_service_key, auth::verify_bearer, config::IdpUserDeletion, error::ServiceError,
};

#[utoipa::path(
    delete,
    path = "/v1/account",
    tag = "auth",
    security(
        ("service_key" = []),
        ("bearer_auth" = [])
    ),
    responses(
        (status = 204, description = "Deletion accepted; the IdP user is deleted only when IDP_USER_DELETION=auth0"),
        (status = 401, description = "Missing or invalid credentials"),
        (status = 500, description = "Account deletion service failure")
    )
)]
pub(crate) async fn delete_account(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> std::result::Result<StatusCode, ServiceError> {
    require_service_key(&headers, &state.settings)?;
    let principal = verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?;
    // The registry data goes first: the registry asks this service whether the user may delete the
    // workspace, so it needs the rows that the local deletion removes. A registry failure is logged
    // for the operator and never blocks the account deletion.
    let owned_workspaces = state
        .workspace_repository
        .sole_owned_workspaces(&principal.user_id)
        .await?;
    crate::registry_cleanup::delete_registry_data(
        &state.client,
        &principal.user_id,
        &owned_workspaces,
    )
    .await;
    // Local rows go next, in every mode: a retry after an IdP failure still deletes the IdP user.
    let deleted_workspaces = state
        .workspace_repository
        .delete_user(&principal.user_id)
        .await?;
    state
        .user_capability_repository
        .delete_profile(&principal.user_id)
        .await?;
    if !deleted_workspaces.is_empty() {
        tracing::warn!(
            ?deleted_workspaces,
            "workspaces deleted with their sole owner"
        );
    }
    if state.settings.idp_user_deletion == IdpUserDeletion::None {
        // The only record that tells the identity-provider admin which login account to remove.
        tracing::warn!(
            subject = %principal.auth0_sub,
            "IdP user kept: IDP_USER_DELETION=none, the identity-provider admin removes it"
        );
        return Ok(StatusCode::NO_CONTENT);
    }
    delete_idp_user(&state, &principal.auth0_sub).await?;
    Ok(StatusCode::NO_CONTENT)
}
