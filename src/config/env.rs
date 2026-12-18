use std::time::Duration;

use crate::error::ServiceError;

pub(super) fn env_or(key: &str, fallback: &str) -> String {
    var(key).unwrap_or_else(|| fallback.to_string())
}

/// Reads `key`. An `AUTH0_*` name also has an `OIDC_*` alias that wins when set and nonblank.
fn var(key: &str) -> Option<String> {
    var_with(key, |name| std::env::var(name).ok())
}

fn var_with(key: &str, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    key.strip_prefix("AUTH0_")
        .and_then(|rest| lookup(&format!("OIDC_{rest}")))
        .filter(|value| !value.trim().is_empty())
        .or_else(|| lookup(key))
}

/// Unset uses the fallback. Set but blank is an error, never an empty value.
pub(super) fn env_or_non_blank(key: &str, fallback: &str) -> Result<String, ServiceError> {
    non_blank_setting(key, std::env::var(key).ok(), fallback)
}

fn non_blank_setting(
    key: &str,
    value: Option<String>,
    fallback: &str,
) -> Result<String, ServiceError> {
    match value {
        None => Ok(fallback.to_string()),
        Some(value) if value.trim().is_empty() => Err(ServiceError::Configuration(format!(
            "{key} must not be blank when set"
        ))),
        Some(value) => Ok(value),
    }
}

pub(super) fn require_env(key: &str) -> Result<String, ServiceError> {
    let value = env_or(key, "");
    require_setting(key, &value)?;
    Ok(value)
}

pub(super) fn require_setting(key: &str, value: &str) -> Result<(), ServiceError> {
    if value.trim().is_empty() {
        return Err(ServiceError::Configuration(format!("{key} is required")));
    }
    Ok(())
}

pub(super) fn env_first(keys: &[&str]) -> Option<String> {
    first_non_blank(keys.iter().map(|key| var(key)))
}

fn first_non_blank(values: impl Iterator<Item = Option<String>>) -> Option<String> {
    values.flatten().find(|value| !value.trim().is_empty())
}

pub(super) fn duration_from_env(
    key: &str,
    fallback_seconds: u64,
) -> Result<Duration, ServiceError> {
    let value = env_or(key, &fallback_seconds.to_string());
    duration_from_setting(key, &value)
}

fn duration_from_setting(key: &str, value: &str) -> Result<Duration, ServiceError> {
    let seconds = value
        .trim()
        .parse::<u64>()
        .map_err(|_| ServiceError::Configuration(format!("{key} must be a positive integer")))?;
    if seconds == 0 {
        return Err(ServiceError::Configuration(format!(
            "{key} must be greater than zero"
        )));
    }
    Ok(Duration::from_secs(seconds))
}

/// Blank or whitespace-only values count as unset.
pub(super) fn optional_web_client_id(value: Option<String>) -> Option<String> {
    value
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
}

#[cfg(test)]
#[path = "env_tests.rs"]
mod tests;
