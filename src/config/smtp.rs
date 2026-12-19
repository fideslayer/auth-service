use super::env::{env_first, env_or};
use crate::error::ServiceError;

/// How the SMTP connection is secured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpTls {
    /// Plain connection upgraded with STARTTLS (usual for port 587).
    Starttls,
    /// TLS from the first byte (usual for port 465).
    Implicit,
    /// No encryption; only for a trusted local relay.
    None,
}

/// Invitation email through an SMTP relay. Used when `RESEND_API_KEY` is not set.
#[derive(Debug, Clone)]
pub struct SmtpSettings {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub password: Option<String>,
    pub from: String,
    pub tls: SmtpTls,
}

impl SmtpSettings {
    /// `None` when `SMTP_HOST` is unset. `default_from` is used when `SMTP_FROM` is unset.
    pub(super) fn from_env(default_from: &str) -> Result<Option<Self>, ServiceError> {
        let Some(host) = env_first(&["SMTP_HOST"]) else {
            return Ok(None);
        };
        let tls = match env_or("SMTP_TLS", "starttls").trim() {
            "starttls" => SmtpTls::Starttls,
            "tls" => SmtpTls::Implicit,
            "none" => SmtpTls::None,
            other => {
                return Err(ServiceError::Configuration(format!(
                    "SMTP_TLS must be starttls, tls or none, not {other}"
                )))
            }
        };
        let port = env_or("SMTP_PORT", &default_port(tls).to_string());
        Ok(Some(Self {
            host,
            port: port.trim().parse().map_err(|_| {
                ServiceError::Configuration("SMTP_PORT must be a port number".to_string())
            })?,
            user: env_first(&["SMTP_USER"]),
            password: env_first(&["SMTP_PASSWORD"]),
            from: env_first(&["SMTP_FROM"]).unwrap_or_else(|| default_from.to_string()),
            tls,
        }))
    }
}

/// The port a relay listens on when `SMTP_PORT` is unset: 465 for implicit TLS, 25 for none, else 587.
pub(super) fn default_port(tls: SmtpTls) -> u16 {
    match tls {
        SmtpTls::Starttls => 587,
        SmtpTls::Implicit => 465,
        SmtpTls::None => 25,
    }
}

#[cfg(test)]
#[path = "smtp_tests.rs"]
mod tests;
