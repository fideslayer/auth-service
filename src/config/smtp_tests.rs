use super::{default_port, SmtpTls};

#[test]
fn starttls_defaults_to_the_submission_port() {
    assert_eq!(default_port(SmtpTls::Starttls), 587);
}

#[test]
fn implicit_tls_defaults_to_the_smtps_port() {
    assert_eq!(default_port(SmtpTls::Implicit), 465);
}

#[test]
fn no_tls_defaults_to_the_plain_smtp_port() {
    assert_eq!(default_port(SmtpTls::None), 25);
}
