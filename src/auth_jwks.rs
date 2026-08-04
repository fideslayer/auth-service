use jsonwebtoken::jwk::{Jwk, JwkSet};

use crate::{error::ServiceError, settings::Settings};

pub(super) async fn load_jwks(
    client: &reqwest::Client,
    settings: &Settings,
) -> Result<JwkSet, ServiceError> {
    if let Some(jwks_json) = settings
        .jwks_json
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        return serde_json::from_str(jwks_json).map_err(ServiceError::from);
    }
    if settings.jwks_url.trim().is_empty() {
        return Err(ServiceError::Configuration(
            "AUTH0_JWKS_URL is required".to_string(),
        ));
    }
    client
        .get(&settings.jwks_url)
        .send()
        .await?
        .error_for_status()?
        .json::<JwkSet>()
        .await
        .map_err(ServiceError::from)
}

pub(super) fn jwk_by_key_id<'jwks>(jwks: &'jwks JwkSet, kid: &str) -> Option<&'jwks Jwk> {
    jwks.keys
        .iter()
        .find(|jwk| jwk.common.key_id.as_deref() == Some(kid))
}
