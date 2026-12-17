use super::env::env_or_non_blank;
use crate::error::ServiceError;

/// What DELETE /v1/account does with the identity-provider user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdpUserDeletion {
    /// Delete the user through the Auth0 Management API. The default.
    Auth0,
    /// Make no identity-provider call. The customer identity admin removes the user.
    None,
}

/// `IDP_USER_DELETION`: `auth0` (default) or `none`. Set but blank or any other value fails startup.
pub(super) fn from_env() -> Result<IdpUserDeletion, ServiceError> {
    parse(&env_or_non_blank("IDP_USER_DELETION", "auth0")?)
}

fn parse(value: &str) -> Result<IdpUserDeletion, ServiceError> {
    match value {
        "auth0" => Ok(IdpUserDeletion::Auth0),
        "none" => Ok(IdpUserDeletion::None),
        _ => Err(ServiceError::Configuration(
            "IDP_USER_DELETION must be auth0 or none".to_string(),
        )),
    }
}

#[cfg(test)]
#[path = "idp_user_deletion_tests.rs"]
mod tests;
