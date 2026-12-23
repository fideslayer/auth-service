//! Sends the workspace invitation email through Resend, else SMTP. A failure never fails the invite.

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
        return smtp::send_or_skip(settings, invite).await;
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

const HTML_TEMPLATE: &str = include_str!("../../email-templates/workspace-invite.html");
const TEXT_TEMPLATE: &str = include_str!("../../email-templates/workspace-invite.txt");
const SUBJECT_TEMPLATE: &str = include_str!("../../email-templates/workspace-invite.subject.txt");

/// Returns `(subject, html, text)`. The `.html` template escapes names and
/// addresses; the text parts do not, but control characters in names are
/// replaced with spaces so a name cannot start a new line or header in the
/// subject or the plain-text body.
///
/// # Panics
///
/// Panics if a bundled template does not parse, which the tests rule out.
pub(crate) fn render(
    settings: &InviteEmailSettings,
    invite: &Invite<'_>,
) -> (String, String, String) {
    let mut env = minijinja::Environment::new();
    for (name, source) in [
        ("workspace-invite.html", HTML_TEMPLATE),
        ("workspace-invite.txt", TEXT_TEMPLATE),
        ("workspace-invite.subject.txt", SUBJECT_TEMPLATE),
    ] {
        env.add_template(name, source)
            .expect("bundled email template parses");
    }
    let inviter = invite
        .inviter
        .map_or_else(|| "A teammate".to_owned(), single_line);
    let context = minijinja::context! {
        inviter => inviter,
        show_inviter => invite.inviter.is_some(),
        workspace => single_line(invite.workspace_name),
        role => invite.role,
        sign_in_url => &settings.web_app_url,
        recipient => invite.to,
    };
    let part = |name: &str| {
        env.get_template(name)
            .and_then(|template| template.render(&context))
            .expect("bundled email template renders")
    };
    (
        part("workspace-invite.subject.txt"),
        part("workspace-invite.html"),
        part("workspace-invite.txt"),
    )
}

/// Replaces every control character, including CR and LF, with a space.
fn single_line(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

mod smtp;

#[cfg(test)]
mod smtp_private_ca_tests;
#[cfg(test)]
mod smtp_tests;
#[cfg(test)]
mod tests;
