use std::{path::Path, time::Duration};

use jsonwebtoken::Algorithm;

use crate::{error::ServiceError, openfga_runtime_config::load_openfga_runtime_config};

#[path = "config/env.rs"]
mod env;

use env::{audiences_from_env, duration_from_env, env_first, env_or, require_env, require_setting};

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_url: String,
    pub issuer: String,
    pub audiences: Vec<String>,
    pub jwks_url: String,
    pub jwks_json: Option<String>,
    pub algorithm: String,
    pub service_api_key: String,
    pub management_client_id: Option<String>,
    pub management_client_secret: Option<String>,
    pub management_audience: Option<String>,
    pub jwks_cache_ttl: Duration,
    pub jwks_request_timeout: Duration,
    pub openfga_api_url: Option<String>,
    pub openfga_store_id: Option<String>,
    pub openfga_authorization_model_id: Option<String>,
}

impl Settings {
    pub fn from_env() -> Result<Self, ServiceError> {
        let openfga_runtime = env_first(&["OPENFGA_RUNTIME_CONFIG_FILE"])
            .map(|path| load_openfga_runtime_config(Path::new(&path)))
            .transpose()?;
        let settings = Self {
            bind_addr: env_or("AUTH_SERVICE_BIND_ADDR", "0.0.0.0:8788"),
            database_url: require_env("AUTH_SERVICE_DATABASE_URL")?,
            issuer: require_env("AUTH0_ISSUER")?,
            audiences: audiences_from_env()?,
            jwks_url: env_or("AUTH0_JWKS_URL", ""),
            jwks_json: env_first(&["AUTH0_JWKS_JSON"]),
            algorithm: env_or("AUTH0_JWT_ALGORITHM", "RS256"),
            service_api_key: require_env("AUTH_SERVICE_API_KEY")?,
            management_client_id: env_first(&["AUTH0_MANAGEMENT_CLIENT_ID"]),
            management_client_secret: env_first(&["AUTH0_MANAGEMENT_CLIENT_SECRET"]),
            management_audience: env_first(&["AUTH0_MANAGEMENT_AUDIENCE"]),
            jwks_cache_ttl: duration_from_env("AUTH0_JWKS_CACHE_TTL_SECONDS", 300)?,
            jwks_request_timeout: duration_from_env("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", 5)?,
            openfga_api_url: openfga_runtime
                .as_ref()
                .map(|runtime| runtime.api_url.clone())
                .or_else(|| env_first(&["OPENFGA_API_URL"])),
            openfga_store_id: openfga_runtime
                .as_ref()
                .map(|runtime| runtime.store_id.clone())
                .or_else(|| env_first(&["OPENFGA_STORE_ID"])),
            openfga_authorization_model_id: openfga_runtime
                .as_ref()
                .map(|runtime| runtime.authorization_model_id.clone())
                .or_else(|| env_first(&["OPENFGA_AUTHORIZATION_MODEL_ID"])),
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
        if self.algorithm != "RS256" {
            return Err(ServiceError::Configuration(
                "AUTH0_JWT_ALGORITHM must be RS256".to_string(),
            ));
        }
        self.algorithm()?;
        let configured_openfga_fields = [
            self.openfga_api_url.as_ref(),
            self.openfga_store_id.as_ref(),
            self.openfga_authorization_model_id.as_ref(),
        ]
        .into_iter()
        .flatten()
        .count();
        if configured_openfga_fields != 0 && configured_openfga_fields != 3 {
            return Err(ServiceError::Configuration(
                "OPENFGA_API_URL, OPENFGA_STORE_ID, and OPENFGA_AUTHORIZATION_MODEL_ID must be configured together".to_string(),
            ));
        }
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

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
