//! Deletes the account's user at Auth0 through the Management API.

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::Url;
use serde::Deserialize;

use super::state::AppState;
use crate::{
    error::ServiceError,
    outbound::{upstream, OutboundError},
};

#[derive(Debug, Deserialize)]
struct ManagementToken {
    access_token: String,
}

/// A user that Auth0 does not know counts as deleted.
pub(super) async fn delete_idp_user(state: &AppState, auth0_sub: &str) -> Result<(), ServiceError> {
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
    let token_failed = OutboundError::at(upstream::AUTH0_TOKEN);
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
        .await
        .map_err(token_failed)?
        .error_for_status()
        .map_err(token_failed)?
        .json::<ManagementToken>()
        .await
        .map_err(token_failed)?;
    let user_url = format!(
        "{}/api/v2/users/{}",
        state.settings.issuer.trim_end_matches('/'),
        percent_encode(auth0_sub)
    );
    let delete_failed = OutboundError::at(upstream::AUTH0_DELETE_USER);
    let response = state
        .client
        .delete(user_url)
        .bearer_auth(token.access_token)
        .send()
        .await
        .map_err(delete_failed)?;
    if response.status() != reqwest::StatusCode::NOT_FOUND {
        response.error_for_status().map_err(delete_failed)?;
    }
    Ok(())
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
