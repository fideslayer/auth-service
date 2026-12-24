use std::sync::{Arc, Mutex};

use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader},
    net::TcpListener,
};

use super::{send, EmailDelivery, Invite};
use crate::config::{InviteEmailSettings, SmtpSettings, SmtpTls};

/// Speaks SMTP on `stream` and keeps every DATA line in `log`.
pub(super) async fn serve_smtp<S: AsyncRead + AsyncWrite + Unpin>(
    stream: S,
    log: Arc<Mutex<String>>,
) {
    let (reader, mut writer) = tokio::io::split(stream);
    let mut lines = BufReader::new(reader).lines();
    writer.write_all(b"220 fake\r\n").await.unwrap();
    let mut in_data = false;
    while let Ok(Some(line)) = lines.next_line().await {
        if in_data {
            if line == "." {
                in_data = false;
                writer.write_all(b"250 queued\r\n").await.unwrap();
            } else {
                log.lock().unwrap().push_str(&format!("{line}\n"));
            }
            continue;
        }
        let reply = match line
            .split(' ')
            .next()
            .unwrap()
            .to_ascii_uppercase()
            .as_str()
        {
            "DATA" => {
                in_data = true;
                "354 go\r\n"
            }
            "QUIT" => "221 bye\r\n",
            _ => "250 ok\r\n",
        };
        writer.write_all(reply.as_bytes()).await.unwrap();
    }
}

/// A one-connection SMTP server. Returns its port and every DATA line it received.
async fn fake_smtp() -> (u16, Arc<Mutex<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let received = Arc::new(Mutex::new(String::new()));
    let log = received.clone();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        serve_smtp(stream, log).await;
    });
    (port, received)
}

pub(super) fn settings(port: u16) -> InviteEmailSettings {
    InviteEmailSettings {
        smtp: Some(SmtpSettings {
            host: "127.0.0.1".to_string(),
            port,
            user: None,
            password: None,
            from: "FidesLayer <invites@fideslayer.test>".to_string(),
            tls: SmtpTls::None,
            ca_certificates: Vec::new(),
        }),
        ..InviteEmailSettings::default()
    }
}

pub(super) fn invite() -> Invite<'static> {
    Invite {
        to: "invitee@example.com",
        workspace_name: "Team",
        inviter: Some("owner@example.com"),
        role: "member",
    }
}

#[tokio::test]
async fn smtp_sends_the_invitation_when_resend_is_not_set() {
    let (port, received) = fake_smtp().await;

    let delivery = send(&reqwest::Client::new(), &settings(port), &invite()).await;

    assert_eq!(delivery, EmailDelivery::Sent);
    let data = received.lock().unwrap().clone();
    assert!(data.contains("To: invitee@example.com"), "{data}");
    assert!(
        data.contains("Subject: owner@example.com invited you to Team"),
        "{data}"
    );
}

#[tokio::test]
async fn an_unreachable_smtp_server_reports_failed() {
    let port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    let delivery = send(&reqwest::Client::new(), &settings(port), &invite()).await;

    assert_eq!(delivery, EmailDelivery::Failed);
}

#[tokio::test]
async fn resend_wins_over_smtp_when_both_are_set() {
    let (port, received) = fake_smtp().await;
    let settings = InviteEmailSettings {
        resend_api_key: Some("re_key".to_string()),
        resend_api_url: "http://127.0.0.1:1".to_string(),
        ..settings(port)
    };

    let delivery = send(&reqwest::Client::new(), &settings, &invite()).await;

    assert_eq!(delivery, EmailDelivery::Failed);
    assert!(received.lock().unwrap().is_empty());
}

#[tokio::test]
async fn neither_resend_nor_smtp_skips_the_email() {
    let delivery = send(
        &reqwest::Client::new(),
        &InviteEmailSettings::default(),
        &invite(),
    )
    .await;

    assert_eq!(delivery, EmailDelivery::Skipped);
}
