//! SMTP over TLS to a relay whose certificate comes from a private CA.

use std::sync::{Arc, Mutex};

use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair, SanType};
use tokio::net::TcpListener;
use tokio_rustls::{
    rustls::{
        crypto::aws_lc_rs,
        pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
        ServerConfig,
    },
    TlsAcceptor,
};

use super::smtp_tests::{invite, serve_smtp, settings};
use super::{send, EmailDelivery};
use crate::config::{InviteEmailSettings, SmtpSettings, SmtpTls};

/// A private CA and a relay certificate for 127.0.0.1 signed by it.
struct PrivateCa {
    ca_pem: String,
    relay_cert: CertificateDer<'static>,
    relay_key: PrivateKeyDer<'static>,
}

fn private_ca() -> PrivateCa {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca_params = CertificateParams::new(Vec::new()).unwrap();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "Customer relay CA");
    let ca = CertifiedIssuer::self_signed(ca_params, &ca_key).unwrap();

    let relay_key = KeyPair::generate().unwrap();
    let mut relay_params = CertificateParams::new(Vec::new()).unwrap();
    relay_params.subject_alt_names = vec![SanType::IpAddress("127.0.0.1".parse().unwrap())];
    let relay = relay_params.signed_by(&relay_key, &ca).unwrap();

    PrivateCa {
        ca_pem: ca.as_ref().pem(),
        relay_cert: relay.der().clone(),
        relay_key: PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(relay_key.serialize_der())),
    }
}

/// A one-connection SMTP server that speaks implicit TLS with the relay certificate.
async fn fake_tls_smtp(ca: PrivateCa) -> (u16, Arc<Mutex<String>>) {
    let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![ca.relay_cert], ca.relay_key)
        .unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let received = Arc::new(Mutex::new(String::new()));
    let log = received.clone();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        // A client that rejects the certificate makes this handshake fail.
        if let Ok(tls) = acceptor.accept(stream).await {
            serve_smtp(tls, log).await;
        }
    });
    (port, received)
}

fn tls_settings(port: u16, ca_certificates: Vec<String>) -> InviteEmailSettings {
    InviteEmailSettings {
        smtp: Some(SmtpSettings {
            tls: SmtpTls::Implicit,
            ca_certificates,
            ..settings(port).smtp.unwrap()
        }),
        ..InviteEmailSettings::default()
    }
}

#[tokio::test]
async fn a_relay_with_a_private_ca_is_trusted_when_its_ca_is_configured() {
    let ca = private_ca();
    let ca_pem = ca.ca_pem.clone();
    let (port, received) = fake_tls_smtp(ca).await;

    let delivery = send(
        &reqwest::Client::new(),
        &tls_settings(port, vec![ca_pem]),
        &invite(),
    )
    .await;

    assert_eq!(delivery, EmailDelivery::Sent);
    let data = received.lock().unwrap().clone();
    assert!(data.contains("To: invitee@example.com"), "{data}");
}

#[tokio::test]
async fn a_relay_with_a_private_ca_is_rejected_without_its_ca() {
    let (port, received) = fake_tls_smtp(private_ca()).await;

    let delivery = send(
        &reqwest::Client::new(),
        &tls_settings(port, Vec::new()),
        &invite(),
    )
    .await;

    assert_eq!(delivery, EmailDelivery::Failed);
    assert!(received.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_relay_is_rejected_when_another_ca_is_configured() {
    let (port, received) = fake_tls_smtp(private_ca()).await;
    let other_ca = private_ca().ca_pem;

    let delivery = send(
        &reqwest::Client::new(),
        &tls_settings(port, vec![other_ca]),
        &invite(),
    )
    .await;

    assert_eq!(delivery, EmailDelivery::Failed);
    assert!(received.lock().unwrap().is_empty());
}
