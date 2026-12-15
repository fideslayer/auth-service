use super::env::require_env;
use crate::error::ServiceError;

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
}
