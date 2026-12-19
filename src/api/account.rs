use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
};
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::Url;
use serde::Deserialize;

use super::state::AppState;
use crate::{
    auth::require_service_key, auth::verify_bearer, config::IdpUserDeletion, error::ServiceError,
};

#[derive(Debug, Deserialize)]
struct ManagementToken {
    access_token: String,
}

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
        (status = 500, description = "Account deletion service failure"),
        (status = 502, description = "The registry data of an owned workspace could not be deleted; nothing was deleted, retry")
    )
)]
pub(crate) async fn delete_account(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> std::result::Result<StatusCode, ServiceError> {
    require_service_key(&headers, &state.settings)?;
    let principal = verify_bearer(&headers, &state.client, &state.settings, &state.cache).await?;
    // The registry data goes first: the registry asks this service whether the user may delete the
    // workspace, so it needs the rows that the local deletion removes. A failure here aborts before
    // anything is deleted, so the user can retry.
    let owned_workspaces = state
        .workspace_repository
        .sole_owned_workspaces(&principal.user_id)
        .await?;
    crate::registry_cleanup::delete_registry_data(
        &state.client,
        &principal.user_id,
        &owned_workspaces,
    )
    .await?;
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
        tracing::warn!(
            subject = %principal.auth0_sub,
            "IdP user kept: IDP_USER_DELETION=none, the identity-provider admin removes it"
        );
        return Ok(StatusCode::NO_CONTENT);
    }
    let client_id = state
        .settings
        .management_client_id
        .as_deref()
        .ok_or_else(|| {
            ServiceError::Configuration("AUTH0_MANAGEMENT_CLIENT_ID is required".to_string())
        })?;
    let client_secret = state
        .settings
        .management_client_secret
        .as_deref()
        .ok_or_else(|| {
            ServiceError::Configuration("AUTH0_MANAGEMENT_CLIENT_SECRET is required".to_string())
        })?;
    let issuer = Url::parse(&state.settings.issuer).map_err(|error| {
        ServiceError::Configuration(format!("AUTH0_ISSUER is invalid: {error}"))
    })?;
    let domain = issuer.host_str().ok_or_else(|| {
        ServiceError::Configuration("AUTH0_ISSUER must include a domain".to_string())
    })?;
    let audience = state
        .settings
        .management_audience
        .clone()
        .unwrap_or_else(|| format!("https://{domain}/api/v2/"));
    let token_url = auth0_token_url(&state.settings.issuer);
    let token = state
        .client
        .post(token_url)
        .form(&[
            ("grant_type", "client_credentials"),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("audience", audience.as_str()),
        ])
        .send()
        .await?
        .error_for_status()?
        .json::<ManagementToken>()
        .await?;
    let user_url = format!(
        "{}/api/v2/users/{}",
        state.settings.issuer.trim_end_matches('/'),
        percent_encode(&principal.auth0_sub)
    );
    let response = state
        .client
        .delete(user_url)
        .bearer_auth(token.access_token)
        .send()
        .await?;
    if response.status() != reqwest::StatusCode::NOT_FOUND {
        response.error_for_status()?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Everything except RFC 3986 unreserved characters (`A-Z a-z 0-9 - . _ ~`).
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

fn percent_encode(value: &str) -> String {
    utf8_percent_encode(value, PATH_SEGMENT).to_string()
}

fn auth0_token_url(issuer: &str) -> String {
    format!("{}/oauth/token", issuer.trim_end_matches('/'))
}

#[cfg(test)]
#[path = "account_tests.rs"]
mod tests;
