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
fn invite_email_subject_and_text_stay_on_one_line_per_field() {
    let settings = InviteEmailSettings::default();
    let invite = Invite {
        to: "a@example.com",
        workspace_name: "Acme\r\nBcc: victim@example.com\n\nInjected",
        inviter: Some("Mallory\r\nReply-To: x@example.com"),
        role: "member",
    };

    let (subject, _, text) = render(&settings, &invite);

    assert_eq!(
        subject,
        "Mallory  Reply-To: x@example.com invited you to Acme  Bcc: victim@example.com  Injected on FidesLayer"
    );
    assert!(!subject.contains(['\r', '\n']));
    assert_eq!(text.lines().count(), 3);
    assert!(text.starts_with(
        "Mallory  Reply-To: x@example.com invited you to Acme  Bcc: victim@example.com  Injected on FidesLayer as member."
    ));
}

#[test]
fn invite_email_default_inviter_is_unchanged() {
    let settings = InviteEmailSettings::default();
    let invite = Invite {
        to: "a@example.com",
        workspace_name: "Acme",
        inviter: None,
        role: "member",
    };

    let (subject, _, _) = render(&settings, &invite);

    assert_eq!(subject, "A teammate invited you to Acme on FidesLayer");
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
