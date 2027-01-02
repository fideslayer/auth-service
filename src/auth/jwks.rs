use std::{
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use jsonwebtoken::{
    jwk::{Jwk, JwkSet},
    DecodingKey,
};
use tracing::warn;

use crate::{
    config::Settings,
    error::ServiceError,
    outbound::{upstream, OutboundError},
    outbound_trace::trace_headers,
};

#[derive(Clone, Default)]
pub(crate) struct JwksCache {
    value: Arc<RwLock<Option<CachedJwks>>>,
}

struct CachedJwks {
    loaded_at: Instant,
    value: JwkSet,
}

/// Where one issuer's signing keys come from.
pub(crate) struct JwksSource<'a> {
    pub(crate) issuer: &'a str,
    pub(crate) url: &'a str,
    /// Label of the fetch in logs.
    pub(crate) upstream: &'static str,
    /// Environment variable that sets `url`, named in the error when it is blank.
    pub(crate) url_setting: &'static str,
    pub(crate) json: Option<&'a str>,
    pub(crate) cache_ttl: Duration,
    pub(crate) request_timeout: Duration,
}

pub(crate) fn auth0_source(settings: &Settings) -> JwksSource<'_> {
    JwksSource {
        issuer: &settings.issuer,
        url: &settings.jwks_url,
        upstream: upstream::AUTH0_JWKS,
        url_setting: "AUTH0_JWKS_URL",
        json: settings.jwks_json.as_deref(),
        cache_ttl: settings.jwks_cache_ttl,
        request_timeout: settings.jwks_request_timeout,
    }
}

pub(crate) fn github_source(settings: &Settings) -> JwksSource<'_> {
    JwksSource {
        issuer: &settings.github_oidc.issuer,
        url: &settings.github_oidc.jwks_url,
        upstream: upstream::GITHUB_JWKS,
        url_setting: "GITHUB_OIDC_JWKS_URL",
        json: settings.github_oidc.jwks_json.as_deref(),
        cache_ttl: settings.jwks_cache_ttl,
        request_timeout: settings.jwks_request_timeout,
    }
}

pub(crate) async fn load_jwks(
    client: &reqwest::Client,
    source: &JwksSource<'_>,
    cache: &JwksCache,
    force_refresh: bool,
) -> Result<JwkSet, ServiceError> {
    if let Some(jwks_json) = source.json.filter(|value| !value.trim().is_empty()) {
        return serde_json::from_str(jwks_json).map_err(ServiceError::from);
    }
    if source.url.trim().is_empty() {
        return Err(ServiceError::Configuration(format!(
            "{} is required for issuer {}",
            source.url_setting, source.issuer
        )));
    }
    if !force_refresh {
        match cache.value.read() {
            Ok(guard) => {
                if let Some(cached) = guard
                    .as_ref()
                    .filter(|entry| entry.loaded_at.elapsed() < source.cache_ttl)
                {
                    return Ok(cached.value.clone());
                }
            }
            Err(err) => {
                warn!(issuer = source.issuer, %err, "JWKS cache not read: fetching the keys");
            }
        }
    }
    let failed = OutboundError::at(source.upstream);
    client
        .get(source.url)
        .headers(trace_headers())
        .timeout(source.request_timeout)
        .send()
        .await
        .map_err(failed)?
        .error_for_status()
        .map_err(failed)?
        .json::<JwkSet>()
        .await
        .inspect(|value| match cache.value.write() {
            Ok(mut guard) => {
                *guard = Some(CachedJwks {
                    loaded_at: Instant::now(),
                    value: value.clone(),
                });
            }
            Err(err) => {
                warn!(issuer = source.issuer, %err, "JWKS cache not updated");
            }
        })
        .map_err(|error| failed(error).into())
}

/// Returns the signing key for `kid`, refetching the JWKS once on a miss.
pub(crate) async fn decoding_key_for_kid(
    client: &reqwest::Client,
    source: &JwksSource<'_>,
    cache: &JwksCache,
    kid: &str,
) -> Result<DecodingKey, ServiceError> {
    let jwks = load_jwks(client, source, cache, false).await?;
    let jwk = match jwk_by_key_id(&jwks, kid) {
        Some(jwk) => jwk.clone(),
        None if source.json.is_none() => {
            let refreshed = load_jwks(client, source, cache, true).await?;
            jwk_by_key_id(&refreshed, kid)
                .ok_or(ServiceError::Unauthorized)?
                .clone()
        }
        None => return Err(ServiceError::Unauthorized),
    };
    // The key comes from our own key source: a bad one is our fault, not the caller's.
    DecodingKey::from_jwk(&jwk).map_err(|error| {
        ServiceError::Configuration(format!("unusable signing key in the JWKS: {error}"))
    })
}

fn jwk_by_key_id<'jwks>(jwks: &'jwks JwkSet, kid: &str) -> Option<&'jwks Jwk> {
    jwks.keys
        .iter()
        .find(|jwk| jwk.common.key_id.as_deref() == Some(kid))
}

#[cfg(test)]
#[path = "jwks_tests.rs"]
mod tests;
