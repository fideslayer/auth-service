use crate::config::InviteEmailSettings;
use crate::invitation_email::{render, Invite};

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
    assert!(html.contains("&lt;script&gt;x&lt;/script&gt;"));
    assert!(html.contains("a&amp;b@example.com"));
    assert!(text.contains("<script>x</script>"));
}
