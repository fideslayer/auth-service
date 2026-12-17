use reqwest::Url;

use crate::error::ServiceError;

pub(super) fn additional_issuers_from_setting(
    configured: &str,
) -> Result<Vec<String>, ServiceError> {
    configured
        .split(',')
        .map(str::trim)
        .filter(|issuer| !issuer.is_empty())
        .map(|issuer| match Url::parse(issuer) {
            Ok(url) if matches!(url.scheme(), "http" | "https") => Ok(issuer.to_owned()),
            _ => Err(ServiceError::Configuration(format!(
                "AUTH0_ADDITIONAL_ISSUERS entry {issuer} must be an http or https URL"
            ))),
        })
        .collect()
}
