use tokio::{io::AsyncWriteExt, net::TcpListener};

use super::{
    send,
    smtp_tests::{invite, settings},
    EmailDelivery,
};
use crate::log_buffer::LogBuffer;

#[tokio::test]
async fn a_rejecting_relay_logs_the_status_and_not_the_recipient() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let reply = b"554 invitee@example.com rejected\r\n";
        stream.write_all(reply).await.unwrap();
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    });
    let (logs, _guard) = LogBuffer::capture();

    let delivery = send(&reqwest::Client::new(), &settings(port), &invite()).await;

    assert_eq!(delivery, EmailDelivery::Failed);
    let text = logs.text();
    assert!(text.contains("SMTP status 554"), "{text}");
    assert!(!text.contains("invitee@example.com"), "{text}");
}
