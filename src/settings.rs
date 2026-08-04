use jsonwebtoken::Algorithm;

use crate::error::ServiceError;

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub issuer: String,
    pub audience: String,
    pub jwks_url: String,
    pub jwks_json: Option<String>,
    pub algorithm: String,
    pub service_api_key: String,
}

impl Settings {
    pub fn from_env() -> Result<Self, ServiceError> {
        let settings = Self {
            bind_addr: env_or("AUTH_SERVICE_BIND_ADDR", "0.0.0.0:8788"),
            issuer: require_env("AUTH0_ISSUER")?,
            audience: require_env("AUTH0_AUDIENCE")?,
            jwks_url: env_or("AUTH0_JWKS_URL", ""),
            jwks_json: env_first(&["AUTH0_JWKS_JSON"]),
            algorithm: env_or("AUTH0_JWT_ALGORITHM", "RS256"),
            service_api_key: require_env("AUTH_SERVICE_API_KEY")?,
        };
        settings.validate_for_startup()?;
        Ok(settings)
    }

    pub fn validate_for_startup(&self) -> Result<(), ServiceError> {
        require_setting("AUTH0_ISSUER", &self.issuer)?;
        require_setting("AUTH0_AUDIENCE", &self.audience)?;
        require_setting("AUTH_SERVICE_API_KEY", &self.service_api_key)?;
        if self
            .jwks_json
            .as_ref()
            .is_none_or(|value| value.trim().is_empty())
        {
            require_setting("AUTH0_JWKS_URL", &self.jwks_url)?;
            if self.algorithm != "RS256" {
                return Err(ServiceError::Configuration(
                    "AUTH0_JWT_ALGORITHM must be RS256 outside inline JWKS tests".to_string(),
                ));
            }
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

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

fn require_env(key: &str) -> Result<String, ServiceError> {
    let value = env_or(key, "");
    require_setting(key, &value)?;
    Ok(value)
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
