use std::time::Duration;

use jsonwebtoken::Algorithm;
use reqwest::Url;

use crate::error::ServiceError;

mod audiences;
#[path = "config/env.rs"]
mod env;
#[path = "config/github_oidc.rs"]
mod github_oidc;
pub use github_oidc::GithubOidcSettings;

use audiences::audiences_from_env;
use env::{duration_from_env, env_first, env_or, require_env, require_setting};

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
    /// Public client id of the browser web app; used to tell session tokens apart.
    #[allow(dead_code)] // shortcut: read by verify in the stacked PR, remove the allow there
    pub web_client_id: Option<String>,
    pub jwks_cache_ttl: Duration,
    pub jwks_request_timeout: Duration,
    pub github_oidc: GithubOidcSettings,
}

fn additional_issuers_from_setting(configured: &str) -> Result<Vec<String>, ServiceError> {
    configured
        .split(',')
        .map(str::trim)
        .filter(|issuer| !issuer.is_empty())
        .map(|issuer| match Url::parse(issuer) {
            Ok(url) if url.scheme() == "https" && issuer.ends_with('/') => Ok(issuer.to_owned()),
            _ => Err(ServiceError::Configuration(format!(
                "AUTH0_ADDITIONAL_ISSUERS entry {issuer} must be an https URL ending in /"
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
            web_client_id: optional_web_client_id(env_first(&["AUTH0_WEB_CLIENT_ID"])),
            jwks_cache_ttl: duration_from_env("AUTH0_JWKS_CACHE_TTL_SECONDS", 300)?,
            jwks_request_timeout: duration_from_env("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", 5)?,
            github_oidc: GithubOidcSettings::from_env()?,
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
        if self.github_oidc.jwks_json.is_none() {
            require_setting("GITHUB_OIDC_JWKS_URL", &self.github_oidc.jwks_url)?;
        }
        if self.algorithm != "RS256" {
            return Err(ServiceError::Configuration(
                "AUTH0_JWT_ALGORITHM must be RS256".to_string(),
            ));
        }
        self.algorithm()?;

        Ok(())
    }

    pub fn algorithm(&self) -> Result<Algorithm, ServiceError> {
        match self.algorithm.as_str() {
            "RS256" => Ok(Algorithm::RS256),
            "HS256" => Ok(Algorithm::HS256),
            _ => Err(ServiceError::Configuration(format!(
                "unsupported AUTH0_JWT_ALGORITHM {}",
                self.algorithm
            ))),
        }
    }
}

/// Blank or whitespace-only values count as unset.
fn optional_web_client_id(value: Option<String>) -> Option<String> {
    value
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "config_tests_more.rs"]
mod tests_more;

#[cfg(test)]
mod web_client_id_tests {
    use super::optional_web_client_id;

    #[test]
    fn web_client_id_is_trimmed_and_blank_or_missing_is_unset() {
        assert_eq!(
            optional_web_client_id(Some(" id \n".into())),
            Some("id".into())
        );
        assert_eq!(optional_web_client_id(Some(" \t".into())), None);
        assert_eq!(optional_web_client_id(None), None);
    }
}
