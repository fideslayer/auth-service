use super::env::{env_first, env_or, env_or_non_blank};
use crate::error::ServiceError;

const DEFAULT_ISSUER: &str = "https://token.actions.githubusercontent.com";
const DEFAULT_AUDIENCE: &str = "https://registry.fideslayer.com";

/// Settings for verifying GitHub Actions OIDC ID tokens.
#[derive(Debug, Clone)]
pub struct GithubOidcSettings {
    /// False when no GitHub Actions workflow verifies against this service; no JWKS is required.
    pub enabled: bool,
    pub issuer: String,
    pub audience: String,
    pub jwks_url: String,
    pub jwks_json: Option<String>,
}

impl Default for GithubOidcSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            issuer: DEFAULT_ISSUER.to_string(),
            audience: DEFAULT_AUDIENCE.to_string(),
            jwks_url: format!("{DEFAULT_ISSUER}/.well-known/jwks"),
            jwks_json: None,
        }
    }
}

impl GithubOidcSettings {
    pub(super) fn from_env() -> Result<Self, ServiceError> {
        let defaults = Self::default();
        let issuer = env_or_non_blank("GITHUB_OIDC_ISSUER", &defaults.issuer)?;
        Ok(Self {
            enabled: env_or("GITHUB_OIDC_ENABLED", "true").trim() != "false",
            jwks_url: env_or(
                "GITHUB_OIDC_JWKS_URL",
                &format!("{issuer}/.well-known/jwks"),
            ),
            issuer,
            audience: env_or_non_blank("GITHUB_OIDC_AUDIENCE", &defaults.audience)?,
            jwks_json: env_first(&["GITHUB_OIDC_JWKS_JSON"]),
        })
    }
}
