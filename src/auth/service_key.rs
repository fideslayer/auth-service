use axum::http::HeaderMap;
use subtle::ConstantTimeEq;

use crate::{config::Settings, error::ServiceError};

pub fn require_service_key(headers: &HeaderMap, settings: &Settings) -> Result<(), ServiceError> {
    let provided = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok())
        .ok_or(ServiceError::Unauthorized)?;
    if !bool::from(
        provided
            .as_bytes()
            .ct_eq(settings.service_api_key.as_bytes()),
    ) {
        return Err(ServiceError::Unauthorized);
    }
    Ok(())
}
