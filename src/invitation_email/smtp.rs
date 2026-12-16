//! SMTP delivery of the invitation email, used when Resend is not configured.

use lettre::{
    message::{Mailbox, MultiPart},
    transport::smtp::authentication::Credentials,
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
            tracing::error!(error = %error, "invitation email over SMTP failed");
            tracing::Span::current().record("otel.status_code", "ERROR");
            EmailDelivery::Failed
        }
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
    let builder = match smtp.tls {
        SmtpTls::Starttls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp.host)?,
        SmtpTls::Implicit => AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp.host)?,
        SmtpTls::None => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&smtp.host),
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
