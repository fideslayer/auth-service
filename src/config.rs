use std::time::Duration;

use jsonwebtoken::Algorithm;

use crate::error::ServiceError;

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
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
        let settings = Self {
            bind_addr: env_or("AUTH_SERVICE_BIND_ADDR", "0.0.0.0:8788"),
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
            openfga_api_url: env_first(&["OPENFGA_API_URL"]),
            openfga_store_id: env_first(&["OPENFGA_STORE_ID"]),
            openfga_authorization_model_id: env_first(&["OPENFGA_AUTHORIZATION_MODEL_ID"]),
        };
        settings.validate_for_startup()?;
        Ok(settings)
    }

    pub fn validate_for_startup(&self) -> Result<(), ServiceError> {
        require_setting("AUTH0_ISSUER", &self.issuer)?;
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

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

fn require_env(key: &str) -> Result<String, ServiceError> {
    let value = env_or(key, "");
    require_setting(key, &value)?;
    Ok(value)
}

fn audiences_from_env() -> Result<Vec<String>, ServiceError> {
    let configured = match std::env::var("AUTH0_AUDIENCES") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => require_env("AUTH0_AUDIENCE")?,
    };
    let audiences = configured
        .split(',')
        .map(str::trim)
        .filter(|audience| !audience.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if audiences.is_empty() {
        return Err(ServiceError::Configuration(
            "AUTH0_AUDIENCES must contain at least one audience".to_string(),
        ));
    }
    Ok(audiences)
}

fn require_setting(key: &str, value: &str) -> Result<(), ServiceError> {
    if value.trim().is_empty() {
        return Err(ServiceError::Configuration(format!("{key} is required")));
    }
    Ok(())
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

fn duration_from_env(key: &str, fallback_seconds: u64) -> Result<Duration, ServiceError> {
    let value = env_or(key, &fallback_seconds.to_string());
    let seconds = value
        .parse::<u64>()
        .map_err(|_| ServiceError::Configuration(format!("{key} must be a positive integer")))?;
    if seconds == 0 {
        return Err(ServiceError::Configuration(format!(
            "{key} must be greater than zero"
        )));
    }
    Ok(Duration::from_secs(seconds))
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
