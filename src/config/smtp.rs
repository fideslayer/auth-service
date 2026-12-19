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
    /// Extra CA certificates (PEM, one block each) to trust besides the public roots,
    /// read from the `SMTP_CA_FILE` bundle. Empty when the relay uses a public CA.
    pub ca_certificates: Vec<String>,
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
        let ca_certificates = match env_first(&["SMTP_CA_FILE"]) {
            Some(path) => load_ca_certificates(&path)?,
            None => Vec::new(),
        };
        Ok(Some(Self {
            host,
            port: port.trim().parse().map_err(|_| {
                ServiceError::Configuration("SMTP_PORT must be a port number".to_string())
            })?,
            user: env_first(&["SMTP_USER"]),
            password: env_first(&["SMTP_PASSWORD"]),
            from: env_first(&["SMTP_FROM"]).unwrap_or_else(|| default_from.to_string()),
            tls,
            ca_certificates,
        }))
    }
}

/// Reads the PEM bundle at `path` and returns its certificates, one PEM block each.
/// An unreadable file or a file without a certificate is a configuration error.
pub(super) fn load_ca_certificates(path: &str) -> Result<Vec<String>, ServiceError> {
    let text = std::fs::read_to_string(path).map_err(|error| {
        ServiceError::Configuration(format!("SMTP_CA_FILE {path} cannot be read: {error}"))
    })?;
    let certificates = split_pem_certificates(&text);
    if certificates.is_empty() {
        return Err(ServiceError::Configuration(format!(
            "SMTP_CA_FILE {path} holds no PEM certificate"
        )));
    }
    Ok(certificates)
}

/// The `CERTIFICATE` blocks of a PEM bundle, each with its BEGIN and END lines.
pub(super) fn split_pem_certificates(text: &str) -> Vec<String> {
    const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
    const END: &str = "-----END CERTIFICATE-----";
    let mut blocks = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(BEGIN) {
        let after = &rest[start..];
        let Some(end) = after.find(END) else { break };
        let block_end = end + END.len();
        blocks.push(format!("{}\n", &after[..block_end]));
        rest = &after[block_end..];
    }
    blocks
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
