use super::env::{env_first, env_or_non_blank};
use crate::error::ServiceError;

const DEFAULT_FROM: &str = "FidesLayer <invites@fideslayer.com>";
const DEFAULT_WEB_APP_URL: &str = "https://app.fideslayer.com";
const DEFAULT_RESEND_API_URL: &str = "https://api.resend.com";

/// Settings for the invitation email sent through Resend. An unset key disables sending.
#[derive(Debug, Clone)]
pub struct InviteEmailSettings {
    pub resend_api_key: Option<String>,
    pub resend_api_url: String,
    pub from: String,
    pub web_app_url: String,
}

impl Default for InviteEmailSettings {
    fn default() -> Self {
        Self {
            resend_api_key: None,
            resend_api_url: DEFAULT_RESEND_API_URL.to_string(),
            from: DEFAULT_FROM.to_string(),
            web_app_url: DEFAULT_WEB_APP_URL.to_string(),
        }
    }
}

impl InviteEmailSettings {
    pub(super) fn from_env() -> Result<Self, ServiceError> {
        let defaults = Self::default();
        Ok(Self {
            resend_api_key: env_first(&["RESEND_API_KEY"]),
            resend_api_url: env_or_non_blank("RESEND_API_URL", &defaults.resend_api_url)?,
            from: env_or_non_blank("INVITE_EMAIL_FROM", &defaults.from)?,
            web_app_url: env_or_non_blank("WEB_APP_URL", &defaults.web_app_url)?,
        })
    }
}
