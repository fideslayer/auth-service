use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair};

use super::{default_port, load_ca_certificates, pem_certificates, SmtpTls};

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

/// A self-signed CA certificate in PEM form, freshly generated.
fn ca_pem(name: &str) -> String {
    let key = KeyPair::generate().unwrap();
    let mut params = CertificateParams::new(Vec::new()).unwrap();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.distinguished_name.push(DnType::CommonName, name);
    params.self_signed(&key).unwrap().pem()
}

#[test]
fn a_ca_bundle_splits_into_one_block_per_certificate() {
    let (one, two) = (ca_pem("One"), ca_pem("Two"));
    let bundle = format!("# customer CA\n{one}\nnotes between\n{two}");

    assert_eq!(pem_certificates(&bundle).unwrap(), vec![one, two]);
}

#[test]
fn text_without_a_certificate_splits_into_nothing() {
    assert!(pem_certificates("-----BEGIN PRIVATE KEY-----\nAAAA\n")
        .unwrap()
        .is_empty());
}

#[test]
fn a_ca_file_loads_its_certificates() {
    let path = std::env::temp_dir().join(format!("smtp-ca-{}.pem", std::process::id()));
    let (one, two) = (ca_pem("One"), ca_pem("Two"));
    std::fs::write(&path, format!("{one}{two}")).unwrap();

    let loaded = load_ca_certificates(path.to_str().unwrap());
    std::fs::remove_file(&path).unwrap();

    assert_eq!(loaded.unwrap(), vec![one, two]);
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

#[test]
fn a_damaged_certificate_is_a_configuration_error() {
    let path = std::env::temp_dir().join(format!("smtp-bad-ca-{}.pem", std::process::id()));
    let damaged = "-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n";
    std::fs::write(&path, damaged).unwrap();

    let error = load_ca_certificates(path.to_str().unwrap()).unwrap_err();
    std::fs::remove_file(&path).unwrap();

    assert!(matches!(
        error,
        crate::error::ServiceError::Configuration(_)
    ));
    assert!(error.to_string().contains("SMTP_CA_FILE"), "{error}");
}
