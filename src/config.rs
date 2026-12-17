use std::time::Duration;

use jsonwebtoken::Algorithm;
use reqwest::Url;

use crate::error::ServiceError;

mod audiences;
#[path = "config/env.rs"]
mod env;
#[path = "config/github_oidc.rs"]
mod github_oidc;
#[path = "config/idp_user_deletion.rs"]
mod idp_user_deletion;
#[path = "config/invite_email.rs"]
mod invite_email;
pub use github_oidc::GithubOidcSettings;
pub use idp_user_deletion::IdpUserDeletion;
pub use invite_email::InviteEmailSettings;

use audiences::audiences_from_env;
use env::{
    duration_from_env, env_first, env_or, optional_web_client_id, require_env, require_setting,
};

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_url: String,
    pub issuer: String,
    pub additional_issuers: Vec<String>,
    pub audiences: Vec<String>,
    pub jwks_url: String,
    pub jwks_json: Option<String>,
    pub algorithm: String,
    pub service_api_key: String,
    pub management_client_id: Option<String>,
    pub management_client_secret: Option<String>,
    pub management_audience: Option<String>,
    /// `IDP_USER_DELETION`: whether DELETE /v1/account also deletes the identity-provider user.
    pub idp_user_deletion: IdpUserDeletion,
    /// Public client id of the browser web app; used to tell session tokens apart.
    pub web_client_id: Option<String>,
    pub jwks_cache_ttl: Duration,
    pub jwks_request_timeout: Duration,
    pub github_oidc: GithubOidcSettings,
    pub invite_email: InviteEmailSettings,
}

fn additional_issuers_from_setting(configured: &str) -> Result<Vec<String>, ServiceError> {
    configured
        .split(',')
        .map(str::trim)
        .filter(|issuer| !issuer.is_empty())
        .map(|issuer| match Url::parse(issuer) {
            Ok(url) if matches!(url.scheme(), "http" | "https") => Ok(issuer.to_owned()),
            _ => Err(ServiceError::Configuration(format!(
                "AUTH0_ADDITIONAL_ISSUERS entry {issuer} must be an http or https URL"
            ))),
        })
        .collect()
}

impl Settings {
    pub fn from_env() -> Result<Self, ServiceError> {
        let settings = Self {
            bind_addr: env_or("AUTH_SERVICE_BIND_ADDR", "0.0.0.0:8788"),
            database_url: require_env("AUTH_SERVICE_DATABASE_URL")?,
            issuer: require_env("AUTH0_ISSUER")?,
            additional_issuers: additional_issuers_from_setting(&env_or(
                "AUTH0_ADDITIONAL_ISSUERS",
                "",
            ))?,
            audiences: audiences_from_env()?,
            jwks_url: env_or("AUTH0_JWKS_URL", ""),
            jwks_json: env_first(&["AUTH0_JWKS_JSON"]),
            algorithm: env_or("AUTH0_JWT_ALGORITHM", "RS256"),
            service_api_key: require_env("AUTH_SERVICE_API_KEY")?,
            management_client_id: env_first(&["AUTH0_MANAGEMENT_CLIENT_ID"]),
            management_client_secret: env_first(&["AUTH0_MANAGEMENT_CLIENT_SECRET"]),
            management_audience: env_first(&["AUTH0_MANAGEMENT_AUDIENCE"]),
            idp_user_deletion: idp_user_deletion::from_env()?,
            web_client_id: optional_web_client_id(env_first(&["AUTH0_WEB_CLIENT_ID"])),
            jwks_cache_ttl: duration_from_env("AUTH0_JWKS_CACHE_TTL_SECONDS", 300)?,
            jwks_request_timeout: duration_from_env("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", 5)?,
            github_oidc: GithubOidcSettings::from_env()?,
            invite_email: InviteEmailSettings::from_env()?,
        };
        settings.validate_for_startup()?;
        Ok(settings)
    }

    pub fn validate_for_startup(&self) -> Result<(), ServiceError> {
        require_setting("AUTH0_ISSUER", &self.issuer)?;
        require_setting("AUTH_SERVICE_DATABASE_URL", &self.database_url)?;
        if self.audiences.is_empty() {
            return Err(ServiceError::Configuration(
                "AUTH0_AUDIENCES must contain at least one audience".to_string(),
            ));
        }
        require_setting("AUTH_SERVICE_API_KEY", &self.service_api_key)?;
        if self
            .jwks_json
            .as_ref()
            .is_none_or(|value| value.trim().is_empty())
        {
            require_setting("AUTH0_JWKS_URL", &self.jwks_url)?;
        }
        if self.github_oidc.enabled && self.github_oidc.jwks_json.is_none() {
            require_setting("GITHUB_OIDC_JWKS_URL", &self.github_oidc.jwks_url)?;
        }
        if !matches!(self.algorithm.as_str(), "RS256" | "ES256") {
            return Err(ServiceError::Configuration(
                "AUTH0_JWT_ALGORITHM must be RS256 or ES256".to_string(),
            ));
        }
        self.algorithm()?;

        Ok(())
    }

    /// Every `iss` form accepted for access tokens: each configured issuer with and without a
    /// trailing slash, because identity providers disagree (Auth0 appends one, Keycloak does not).
    pub fn accepted_issuers(&self) -> Vec<String> {
        std::iter::once(&self.issuer)
            .chain(&self.additional_issuers)
            .flat_map(|issuer| {
                let bare = issuer.trim_end_matches('/');
                [bare.to_owned(), format!("{bare}/")]
            })
            .collect()
    }

    pub fn algorithm(&self) -> Result<Algorithm, ServiceError> {
        match self.algorithm.as_str() {
            "RS256" => Ok(Algorithm::RS256),
            "ES256" => Ok(Algorithm::ES256),
            "HS256" => Ok(Algorithm::HS256),
            _ => Err(ServiceError::Configuration(format!(
                "unsupported AUTH0_JWT_ALGORITHM {}",
                self.algorithm
            ))),
        }
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "config_tests_more.rs"]
mod tests_more;
