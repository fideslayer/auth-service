use super::{render, Invite};
use crate::config::InviteEmailSettings;

#[test]
fn invite_email_escapes_names_in_the_html_part_only() {
    let settings = InviteEmailSettings::default();
    let invite = Invite {
        to: "a&b@example.com",
        workspace_name: "<script>x</script>",
        inviter: None,
        role: "member",
    };

    let (subject, html, text) = render(&settings, &invite);

    assert_eq!(
        subject,
        "A teammate invited you to <script>x</script> on FidesLayer"
    );
    assert!(html.contains("&lt;script&gt;x&lt;&#x2f;script&gt;"));
    assert!(html.contains("a&amp;b@example.com"));
    assert!(text.contains("<script>x</script>"));
}

#[test]
fn invite_email_html_holds_every_escaped_value() {
    let settings = InviteEmailSettings::default();
    let invite = Invite {
        to: "a&b@example.com",
        workspace_name: "<b>Acme</b>",
        inviter: Some("o'neil\"@example.com"),
        role: "<i>owner</i>",
    };

    let (_, html, text) = render(&settings, &invite);

    for escaped in [
        "&lt;b&gt;Acme&lt;&#x2f;b&gt;",
        "a&amp;b@example.com",
        "o&#x27;neil&quot;@example.com",
        "&lt;i&gt;owner&lt;&#x2f;i&gt;",
        &settings.web_app_url.replace('/', "&#x2f;"),
    ] {
        assert!(html.contains(escaped), "html lacks {escaped}");
    }
    assert!(!html.contains("<b>Acme</b>"));
    assert!(text.contains("<b>Acme</b>") && text.contains("this exact email address"));
}

#[tokio::test]
async fn a_failed_resend_call_logs_the_cause_and_upstream_without_the_url() {
    let settings = InviteEmailSettings {
        resend_api_key: Some("key".to_string()),
        resend_api_url: "http://127.0.0.1:1".to_string(),
        ..InviteEmailSettings::default()
    };
    let invite = Invite {
        to: "invitee@example.com",
        workspace_name: "Team",
        inviter: None,
        role: "member",
    };
    let (logs, _guard) = crate::log_buffer::LogBuffer::capture();

    let delivery = super::send(&reqwest::Client::new(), &settings, &invite).await;

    assert_eq!(delivery, super::EmailDelivery::Failed);
    let text = logs.text();
    assert!(
        text.contains(crate::outbound::upstream::RESEND_EMAILS),
        "{text}"
    );
    assert!(text.contains("Connection refused"), "{text}");
    assert!(!text.contains("127.0.0.1"), "{text}");
}
