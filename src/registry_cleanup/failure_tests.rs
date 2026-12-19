use std::time::Duration;

use axum::http::StatusCode;

use super::{
    delete_with_settings,
    hosted_delete::delete_hosted,
    mock_registry::{hosted, settings, start_registry},
};

const USER: &str = "auth0|owner";

#[tokio::test]
async fn a_client_error_that_cannot_recover_is_not_retried() {
    for status in [
        StatusCode::BAD_REQUEST,
        StatusCode::UNAUTHORIZED,
        StatusCode::FORBIDDEN,
    ] {
        let (base_url, registry) = start_registry(&[status, status, status]).await;
        let (settings, _) = settings(&base_url);

        let outcome = delete_hosted(
            &reqwest::Client::new(),
            &settings,
            USER,
            "workspace_1",
            Duration::ZERO,
        )
        .await;

        assert!(outcome.is_err());
        assert_eq!(registry.requests.lock().unwrap().len(), 1, "{status}");
    }
}

#[tokio::test]
async fn a_failed_workspace_does_not_stop_the_next_one() {
    let (base_url, registry) = start_registry(&[StatusCode::FORBIDDEN]).await;
    let (settings, _) = settings(&base_url);
    let (first, second) = (hosted("workspace_a"), hosted("workspace_b"));

    delete_with_settings(
        &reqwest::Client::new(),
        &settings,
        USER,
        &[&first, &second],
        Duration::ZERO,
    )
    .await;

    let requests = registry.requests.lock().unwrap();
    assert_eq!(requests.len(), 2, "the second workspace is still tried");
    assert_eq!(requests[0].path, "/api/v1/workspaces/workspace_a");
    assert_eq!(requests[1].path, "/api/v1/workspaces/workspace_b");
}

/// Collects formatted log lines so a test can read them.
#[derive(Clone, Default)]
struct LogBuffer(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogBuffer {
    type Writer = LogBuffer;
    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[tokio::test]
async fn a_failed_cleanup_logs_the_workspace_and_registry_delete_failed_without_the_token() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    let failing = StatusCode::INTERNAL_SERVER_ERROR;
    let (base_url, registry) = start_registry(&[failing, failing, failing]).await;
    let (settings, _) = settings(&base_url);
    let workspace = hosted("workspace_1");

    delete_with_settings(
        &reqwest::Client::new(),
        &settings,
        USER,
        &[&workspace],
        Duration::ZERO,
    )
    .await;

    assert_eq!(registry.requests.lock().unwrap().len(), 3, "3 attempts");
    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    let error_line = text
        .lines()
        .find(|line| line.contains("registry_delete_failed"))
        .expect("an error line with registry_delete_failed");
    assert!(error_line.contains("ERROR"));
    assert!(error_line.contains("workspace_1"));
    let token = registry.requests.lock().unwrap()[0]
        .authorization
        .clone()
        .unwrap();
    assert!(!text.contains(token.trim_start_matches("Bearer ")));
}
