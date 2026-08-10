use std::path::Path;

use serde::Deserialize;

use crate::error::ServiceError;

#[derive(Debug, Deserialize)]
pub(crate) struct OpenFgaRuntimeConfig {
    pub(crate) api_url: String,
    pub(crate) store_id: String,
    pub(crate) authorization_model_id: String,
}

pub(crate) fn load_openfga_runtime_config(
    path: &Path,
) -> Result<OpenFgaRuntimeConfig, ServiceError> {
    let content = std::fs::read_to_string(path).map_err(|error| {
        ServiceError::Configuration(format!(
            "OPENFGA_RUNTIME_CONFIG_FILE could not be read: {error}"
        ))
    })?;
    serde_json::from_str(&content).map_err(|error| {
        ServiceError::Configuration(format!(
            "OPENFGA_RUNTIME_CONFIG_FILE must contain valid JSON: {error}"
        ))
    })
}
