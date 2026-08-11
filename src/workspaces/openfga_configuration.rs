use crate::{config::Settings, error::ServiceError};

pub(crate) struct OpenFgaConfiguration<'a> {
    pub(crate) api_url: &'a str,
    pub(crate) store_id: &'a str,
    pub(crate) authorization_model_id: &'a str,
}

impl<'a> OpenFgaConfiguration<'a> {
    pub(crate) fn from_settings(settings: &'a Settings) -> Result<Self, ServiceError> {
        match (
            settings.openfga_api_url.as_deref(),
            settings.openfga_store_id.as_deref(),
            settings.openfga_authorization_model_id.as_deref(),
        ) {
            (Some(api_url), Some(store_id), Some(authorization_model_id)) => Ok(Self {
                api_url,
                store_id,
                authorization_model_id,
            }),
            _ => Err(ServiceError::Configuration(
                "OpenFGA is required for workspace provisioning".into(),
            )),
        }
    }
}
