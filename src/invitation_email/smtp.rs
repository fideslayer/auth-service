//! SMTP delivery of the invitation email, used when Resend is not configured.

use lettre::{
    message::{Mailbox, MultiPart},
    transport::smtp::{
        authentication::Credentials,
        client::{Certificate, Tls, TlsParameters},
    },
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};

use super::{render, EmailDelivery, Invite, SEND_TIMEOUT};
use crate::config::{InviteEmailSettings, SmtpSettings, SmtpTls};

/// Sends through SMTP when `SMTP_HOST` is set; otherwise reports `Skipped`.
pub(super) async fn send_or_skip(
    settings: &InviteEmailSettings,
    invite: &Invite<'_>,
) -> EmailDelivery {
    let Some(smtp) = settings.smtp.as_ref() else {
        tracing::info!("invitation email skipped: neither RESEND_API_KEY nor SMTP_HOST is set");
        return EmailDelivery::Skipped;
    };
    match deliver(smtp, settings, invite).await {
        Ok(()) => EmailDelivery::Sent,
        Err(error) => {
            tracing::error!(error = %log_text(error.as_ref()), "invitation email over SMTP failed");
            tracing::Span::current().record("otel.status_code", "ERROR");
            EmailDelivery::Failed
        }
    }
}

/// The error for the log. A server reply can quote the recipient, so a refused reply keeps
/// only its code, and a reply that does not parse keeps only its kind.
fn log_text(error: &(dyn std::error::Error + 'static)) -> String {
    let Some(smtp) = error.downcast_ref::<lettre::transport::smtp::Error>() else {
        return error.to_string();
    };
    match smtp.status() {
        Some(code) => format!("SMTP status {code}"),
        None if smtp.is_response() => "SMTP response error: unreadable relay reply".to_string(),
        None => format!("SMTP {} error", smtp_kind(smtp)),
    }
}

/// The kind of an SMTP error without its source text, which can quote the relay reply.
fn smtp_kind(smtp: &lettre::transport::smtp::Error) -> &'static str {
    if smtp.is_timeout() {
        "timeout"
    } else if smtp.is_tls() {
        "tls"
    } else if smtp.is_client() {
        "client"
    } else if smtp.is_transport_shutdown() {
        "transport shutdown"
    } else {
        "connection"
    }
}

async fn deliver(
    smtp: &SmtpSettings,
    settings: &InviteEmailSettings,
    invite: &Invite<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (subject, html, text) = render(settings, invite);
    let from: Mailbox = smtp.from.parse()?;
    let message = Message::builder()
        .from(from)
        .to(invite.to.parse()?)
        .subject(subject)
        .multipart(MultiPart::alternative_plain_html(text, html))?;
    let builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&smtp.host);
    let builder = match smtp.tls {
        SmtpTls::Starttls => builder.tls(Tls::Required(tls_parameters(smtp)?)),
        SmtpTls::Implicit => builder.tls(Tls::Wrapper(tls_parameters(smtp)?)),
        SmtpTls::None => builder,
    };
    let builder = builder.port(smtp.port).timeout(Some(SEND_TIMEOUT));
    let builder = match (&smtp.user, &smtp.password) {
        (Some(user), Some(password)) => {
            builder.credentials(Credentials::new(user.clone(), password.clone()))
        }
        _ => builder,
    };
    builder.build().send(message).await?;
    Ok(())
}

/// TLS settings for the relay: the public roots plus every CA of `SMTP_CA_FILE`, so an
/// on-prem relay with a private CA certificate is trusted.
fn tls_parameters(smtp: &SmtpSettings) -> Result<TlsParameters, lettre::transport::smtp::Error> {
    let mut builder = TlsParameters::builder(smtp.host.clone());
    for pem in &smtp.ca_certificates {
        builder = builder.add_root_certificate(Certificate::from_pem(pem.as_bytes())?);
    }
    builder.build()
}
