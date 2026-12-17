//! Sends the workspace invitation email through Resend. A failure never fails the invite.

use std::time::Duration;

use opentelemetry::global;
use opentelemetry_http::HeaderInjector;
use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;

use crate::config::InviteEmailSettings;
use tracing_opentelemetry::OpenTelemetrySpanExt;

const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// What happened to the invitation email. Returned to the caller as `email_delivery`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EmailDelivery {
    Sent,
    Skipped,
    Failed,
}

pub(crate) struct Invite<'a> {
    pub(crate) to: &'a str,
    pub(crate) workspace_name: &'a str,
    pub(crate) inviter: Option<&'a str>,
    pub(crate) role: &'a str,
}

#[tracing::instrument(name = "invitation_email.send", skip_all, fields(otel.status_code = tracing::field::Empty))]
pub(crate) async fn send(
    client: &reqwest::Client,
    settings: &InviteEmailSettings,
    invite: &Invite<'_>,
) -> EmailDelivery {
    let Some(api_key) = settings.resend_api_key.as_deref() else {
        tracing::info!("invitation email skipped: RESEND_API_KEY is not set");
        return EmailDelivery::Skipped;
    };
    let (subject, html, text) = render(settings, invite);
    let url = format!("{}/emails", settings.resend_api_url.trim_end_matches('/'));
    let body = json!({
        "from": settings.from,
        "to": [invite.to],
        "subject": subject,
        "html": html,
        "text": text,
    });
    let mut headers = reqwest::header::HeaderMap::new();
    let context = tracing::Span::current().context();
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&context, &mut HeaderInjector(&mut headers));
    });
    let response = client
        .post(url)
        .headers(headers)
        .bearer_auth(api_key)
        .timeout(SEND_TIMEOUT)
        .json(&body)
        .send()
        .await;
    match response {
        Ok(response) if response.status().is_success() => EmailDelivery::Sent,
        Ok(response) => {
            tracing::error!(status = %response.status(), "invitation email rejected by Resend");
            fail_span();
            EmailDelivery::Failed
        }
        Err(error) => {
            tracing::error!(error = %error.without_url(), "invitation email request failed");
            fail_span();
            EmailDelivery::Failed
        }
    }
}

fn fail_span() {
    tracing::Span::current().record("otel.status_code", "ERROR");
}

/// Returns `(subject, html, text)`. Names and addresses are escaped in the HTML part only.
pub(crate) fn render(
    settings: &InviteEmailSettings,
    invite: &Invite<'_>,
) -> (String, String, String) {
    let inviter = invite.inviter.unwrap_or("A teammate");
    let workspace = invite.workspace_name;
    let role = invite.role;
    let to = invite.to;
    let url = &settings.web_app_url;
    let subject = format!("{inviter} invited you to {workspace} on FidesLayer");
    let text = format!(
        "{inviter} invited you to {workspace} on FidesLayer as {role}.\n\n\
         Sign in at {url} with this exact email address: {to}\n"
    );
    let html = format!(
        "<p>{} invited you to <strong>{}</strong> on FidesLayer as {}.</p>\
         <p><a href=\"{}\">Sign in to FidesLayer</a></p>\
         <p>Sign in with this exact email address: {}</p>",
        escape_html(inviter),
        escape_html(workspace),
        escape_html(role),
        escape_html(url),
        escape_html(to),
    );
    (subject, html, text)
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests;
