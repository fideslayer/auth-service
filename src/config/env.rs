use std::time::Duration;

use crate::error::ServiceError;

pub(super) fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

pub(super) fn require_env(key: &str) -> Result<String, ServiceError> {
    let value = env_or(key, "");
    require_setting(key, &value)?;
    Ok(value)
}

pub(super) fn audiences_from_env() -> Result<Vec<String>, ServiceError> {
    let configured = match std::env::var("AUTH0_AUDIENCES") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => require_env("AUTH0_AUDIENCE")?,
    };
    audiences_from_setting(&configured)
}

fn audiences_from_setting(configured: &str) -> Result<Vec<String>, ServiceError> {
    let audiences = configured
        .split(',')
        .map(str::trim)
        .filter(|audience| !audience.is_empty())
        .flat_map(audience_slash_forms)
        .collect::<Vec<_>>();
    if audiences.is_empty() {
        return Err(ServiceError::Configuration(
            "AUTH0_AUDIENCES must contain at least one audience".to_string(),
        ));
    }
    Ok(audiences)
}

/// A URL audience is accepted with and without one trailing slash, because
/// clients disagree on the form (mcp-gateway#111). Other audiences stay as is.
fn audience_slash_forms(audience: &str) -> Vec<String> {
    if !(audience.starts_with("https://") || audience.starts_with("http://")) {
        return vec![audience.to_owned()];
    }
    let trimmed = audience.strip_suffix('/').unwrap_or(audience);
    vec![trimmed.to_owned(), format!("{trimmed}/")]
}

pub(super) fn require_setting(key: &str, value: &str) -> Result<(), ServiceError> {
    if value.trim().is_empty() {
        return Err(ServiceError::Configuration(format!("{key} is required")));
    }
    Ok(())
}

pub(super) fn env_first(keys: &[&str]) -> Option<String> {
    first_non_blank(keys.iter().map(|key| std::env::var(key).ok()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audiences_from_setting_trims_and_ignores_empty_entries() {
        let audiences = audiences_from_setting(" primary, ,\tsecondary\n, ").unwrap();

        assert_eq!(audiences, ["primary", "secondary"]);
    }

    #[test]
    fn url_audience_without_slash_also_accepts_trailing_slash() {
        let audiences = audiences_from_setting("https://mcp.fideslayer.com").unwrap();

        assert_eq!(
            audiences,
            ["https://mcp.fideslayer.com", "https://mcp.fideslayer.com/"]
        );
    }

    #[test]
    fn url_audience_with_slash_also_accepts_no_slash() {
        let audiences = audiences_from_setting("https://mcp.fideslayer.com/").unwrap();

        assert_eq!(
            audiences,
            ["https://mcp.fideslayer.com", "https://mcp.fideslayer.com/"]
        );
    }

    #[test]
    fn wrong_audience_is_not_added() {
        let audiences = audiences_from_setting("https://mcp.fideslayer.com").unwrap();

        assert!(!audiences.contains(&"https://evil.example.com/".to_string()));
        assert!(!audiences.contains(&"https://mcp.fideslayer.com//".to_string()));
    }

    #[test]
    fn audiences_from_setting_rejects_only_blank_entries() {
        assert!(matches!(
            audiences_from_setting(" ,\t,\n "),
            Err(ServiceError::Configuration(message))
                if message == "AUTH0_AUDIENCES must contain at least one audience"
        ));
    }

    #[test]
    fn duration_from_setting_rejects_invalid_seconds() {
        for value in ["0", "five", "-1", "1.5", "18446744073709551616"] {
            assert!(matches!(
                duration_from_setting("AUTH0_JWKS_CACHE_TTL_SECONDS", value),
                Err(ServiceError::Configuration(message))
                    if message.contains("AUTH0_JWKS_CACHE_TTL_SECONDS")
            ));
        }
    }

    #[test]
    fn duration_from_setting_rejects_whitespace_only_value() {
        assert!(matches!(
            duration_from_setting("AUTH0_JWKS_CACHE_TTL_SECONDS", " \t\n "),
            Err(ServiceError::Configuration(message))
                if message.contains("AUTH0_JWKS_CACHE_TTL_SECONDS")
        ));
    }

    #[test]
    fn duration_from_setting_accepts_positive_seconds() {
        let duration = duration_from_setting("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", "5").unwrap();

        assert_eq!(duration, Duration::from_secs(5));
    }

    #[test]
    fn duration_from_setting_accepts_surrounding_whitespace() {
        let duration =
            duration_from_setting("AUTH0_JWKS_REQUEST_TIMEOUT_SECONDS", " \t5\n").unwrap();

        assert_eq!(duration, Duration::from_secs(5));
    }

    #[test]
    fn first_non_blank_skips_whitespace_only_value_for_later_non_blank_value() {
        let values = [Some("   ".to_string()), Some("second".to_string())];
        assert_eq!(first_non_blank(values.into_iter()), Some("second".into()));
    }

    #[test]
    fn first_non_blank_returns_none_when_all_values_are_blank_or_missing() {
        let values = [None, Some("".to_string()), Some("  \t\n".to_string())];
        assert_eq!(first_non_blank(values.into_iter()), None);
    }

    #[test]
    fn first_non_blank_returns_first_non_blank_value() {
        let values = [Some("first".to_string()), Some("second".to_string())];
        assert_eq!(first_non_blank(values.into_iter()), Some("first".into()));
    }
}
