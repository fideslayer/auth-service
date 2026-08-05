use std::{
    sync::{Arc, RwLock},
    time::Instant,
};

use jsonwebtoken::jwk::{Jwk, JwkSet};

use crate::{config::Settings, error::ServiceError};

#[derive(Clone, Default)]
pub(crate) struct JwksCache {
    value: Arc<RwLock<Option<CachedJwks>>>,
}

struct CachedJwks {
    loaded_at: Instant,
    value: JwkSet,
}

pub(crate) async fn load_jwks(
    client: &reqwest::Client,
    settings: &Settings,
    cache: &JwksCache,
    force_refresh: bool,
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
    if !force_refresh {
        if let Ok(guard) = cache.value.read() {
            if let Some(cached) = guard
                .as_ref()
                .filter(|entry| entry.loaded_at.elapsed() < settings.jwks_cache_ttl)
            {
                return Ok(cached.value.clone());
            }
        }
    }
    client
        .get(&settings.jwks_url)
        .timeout(settings.jwks_request_timeout)
        .send()
        .await?
        .error_for_status()?
        .json::<JwkSet>()
        .await
        .inspect(|value| {
            if let Ok(mut guard) = cache.value.write() {
                *guard = Some(CachedJwks {
                    loaded_at: Instant::now(),
                    value: value.clone(),
                });
            }
        })
        .map_err(ServiceError::from)
}

pub(super) fn jwk_by_key_id<'jwks>(jwks: &'jwks JwkSet, kid: &str) -> Option<&'jwks Jwk> {
    jwks.keys
        .iter()
        .find(|jwk| jwk.common.key_id.as_deref() == Some(kid))
}
