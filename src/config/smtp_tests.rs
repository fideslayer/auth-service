use super::{default_port, load_ca_certificates, split_pem_certificates, SmtpTls};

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

const CA_ONE: &str = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
const CA_TWO: &str = "-----BEGIN CERTIFICATE-----\nBBBB\n-----END CERTIFICATE-----\n";

#[test]
fn a_ca_bundle_splits_into_one_block_per_certificate() {
    let bundle = format!("# customer CA\n{CA_ONE}\nnotes between\n{CA_TWO}");

    assert_eq!(split_pem_certificates(&bundle), vec![CA_ONE, CA_TWO]);
}

#[test]
fn text_without_a_certificate_splits_into_nothing() {
    assert!(split_pem_certificates("-----BEGIN PRIVATE KEY-----\nAAAA\n").is_empty());
}

#[test]
fn a_ca_file_loads_its_certificates() {
    let path = std::env::temp_dir().join(format!("smtp-ca-{}.pem", std::process::id()));
    std::fs::write(&path, format!("{CA_ONE}{CA_TWO}")).unwrap();

    let loaded = load_ca_certificates(path.to_str().unwrap());
    std::fs::remove_file(&path).unwrap();

    assert_eq!(loaded.unwrap(), vec![CA_ONE, CA_TWO]);
}

#[test]
fn a_missing_ca_file_is_a_configuration_error() {
    let error = load_ca_certificates("/nonexistent/smtp-ca.pem").unwrap_err();

    assert!(error.to_string().contains("SMTP_CA_FILE"), "{error}");
}

#[test]
fn a_ca_file_without_a_certificate_is_a_configuration_error() {
    let path = std::env::temp_dir().join(format!("smtp-no-ca-{}.pem", std::process::id()));
    std::fs::write(&path, "not a certificate\n").unwrap();

    let error = load_ca_certificates(path.to_str().unwrap()).unwrap_err();
    std::fs::remove_file(&path).unwrap();

    assert!(error.to_string().contains("no PEM certificate"), "{error}");
}
