//! `WEB_CORS_ALLOWED_ORIGINS`: the web origins that browsers may call the API from.

use axum::http::HeaderValue;
use tracing::{info_span, warn};

use crate::{error::ServiceError, trace_ids::current_trace_ids};

const KEY: &str = "WEB_CORS_ALLOWED_ORIGINS";

pub(super) fn from_env() -> Vec<HeaderValue> {
    // Lossy, so a value that is not UTF-8 is rejected and logged below, not read as unset.
    from_setting(&std::env::var_os(KEY).unwrap_or_default().to_string_lossy())
}

/// A rejected entry is only logged: failing startup could stop a deployment that runs today.
fn from_setting(value: &str) -> Vec<HeaderValue> {
    let _span = info_span!("web_cors_settings").entered();
    let (trace_id, span_id) = current_trace_ids();
    let origins: Vec<HeaderValue> = value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| {
            origin(entry)
                .map_err(|error| warn!(%error, trace_id, span_id, "web CORS origin ignored"))
                .ok()
        })
        .collect();
    if origins.is_empty() {
        warn!(
            trace_id,
            span_id, "{KEY} allows no origin: browsers cannot call this API from a web app"
        );
    }
    origins
}

/// Plain http is accepted only for a loopback host, for local development.
fn is_loopback(url: &reqwest::Url) -> bool {
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// Accepts only the form a browser sends in `Origin`; any other form never matches.
fn origin(entry: &str) -> Result<HeaderValue, ServiceError> {
    reqwest::Url::parse(entry)
        .ok()
        .filter(|url| url.scheme() == "https" || (url.scheme() == "http" && is_loopback(url)))
        .filter(|_| !entry.contains('*'))
        .filter(|url| url.origin().ascii_serialization() == entry)
        .and_then(|_| HeaderValue::from_str(entry).ok())
        .ok_or_else(|| {
            // Anything before `@` can be a credential.
            let shown = entry.rsplit_once('@').map_or(entry, |(_, rest)| rest);
            ServiceError::Configuration(format!(
                "{KEY} entry {shown:?} is not an exact http(s) origin such as https://app.example.com"
            ))
        })
}

#[cfg(test)]
#[path = "web_cors_tests.rs"]
mod tests;
