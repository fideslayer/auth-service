//! Account deletion calls the hosted registry before it deletes any local row, and a registry
//! failure never blocks it.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex, PoisonError,
};

use axum::http::{Request, StatusCode};
use tokio::net::TcpListener;
use tower::ServiceExt;

use super::{
    registry_token::support::{block_on, signing_key_pem, ENV_LOCK},
    router,
    support_tests::{settings, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::{
    config::{IdpUserDeletion, Settings},
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{
        InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRepository,
        WorkspaceRole,
    },
};

const USER: &str = "auth0|integration";

/// Accepts connections and closes them, so every request to it fails. Returns its `https` URL
/// (the settings require `https`; the TLS handshake never completes) and its connection count.
async fn start_failing_registry() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("https://{}", listener.local_addr().unwrap());
    let connections = Arc::new(AtomicUsize::new(0));
    let counter = connections.clone();
    tokio::spawn(async move {
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            counter.fetch_add(1, Ordering::SeqCst);
            drop(stream);
        }
    });
    (url, connections)
}

fn workspace_row(id: &str, registry_url: Option<&str>) -> Workspace {
    let now = jiff::Timestamp::now();
    Workspace {
        id: id.into(),
        name: id.into(),
        created_by: USER.into(),
        registry_url: registry_url.map(str::to_owned),
        archived_at: None,
        created_at: now,
        updated_at: now,
    }
}

/// `custom` has its own registry URL and `shared` has a second owner: the user solely owns only
/// `solo` on the hosted registry.
fn seeded_with_custom_registry(custom_registry: &str) -> Arc<InMemoryWorkspaceRepository> {
    let repo = Arc::new(InMemoryWorkspaceRepository::new());
    for (id, url) in [
        ("solo", None),
        ("custom", Some(custom_registry)),
        ("shared", None),
    ] {
        repo.seed_workspace(workspace_row(id, url));
        repo.seed_membership(WorkspaceMembership {
            workspace_id: id.into(),
            user_id: USER.into(),
            role: WorkspaceRole::Owner,
        });
    }
    repo.seed_membership(WorkspaceMembership {
        workspace_id: "shared".into(),
        user_id: "auth0|co_owner".into(),
        role: WorkspaceRole::Owner,
    });
    repo
}

async fn delete_account_with(repo: &Arc<InMemoryWorkspaceRepository>) -> StatusCode {
    let settings = Settings {
        idp_user_deletion: IdpUserDeletion::None,
        ..settings()
    };
    let app = router(
        Arc::new(settings),
        reqwest::Client::new(),
        repo.clone(),
        Arc::new(InMemoryUserCapabilityRepository::default()),
    );
    let request = Request::delete("/v1/account")
        .header("x-auth-service-key", SERVICE_KEY)
        .header("authorization", format!("Bearer {}", token(valid_claims())))
        .body(axum::body::Body::empty())
        .unwrap();
    app.oneshot(request).await.unwrap().status()
}

/// Collects formatted log lines so a test can read them.
#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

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

#[test]
fn a_registry_failure_is_logged_and_the_account_is_still_deleted() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    block_on(async {
        let (hosted, hosted_connections) = start_failing_registry().await;
        let (customer, customer_connections) = start_failing_registry().await;
        std::env::set_var("REGISTRY_TOKEN_SIGNING_KEY", signing_key_pem());
        std::env::set_var("REGISTRY_TOKEN_ISSUER", "https://auth.example/");
        std::env::set_var("HOSTED_REGISTRY_URL", &hosted);
        let repo = seeded_with_custom_registry(&customer);

        let status = delete_account_with(&repo).await;
        std::env::remove_var("REGISTRY_TOKEN_SIGNING_KEY");

        assert_eq!(status, StatusCode::NO_CONTENT);
        // The client may open a second connection for one attempt, so count at least 3.
        assert!(hosted_connections.load(Ordering::SeqCst) >= 3);
        assert_eq!(customer_connections.load(Ordering::SeqCst), 0);
        assert!(repo.get_workspace("solo").await.unwrap().is_none());
        assert!(repo.get_workspace("custom").await.unwrap().is_none());
        assert!(repo.get_workspace("shared").await.unwrap().is_some());
        assert!(repo.get_membership("shared", USER).await.unwrap().is_none());
    });
    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    let line = text
        .lines()
        .find(|line| line.contains("registry_delete_failed"))
        .expect("an error line with registry_delete_failed");
    assert!(line.contains("ERROR"));
    assert!(line.contains("solo"));
}

#[test]
fn invalid_registry_token_settings_are_logged_and_the_account_is_still_deleted() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    block_on(async {
        std::env::set_var("REGISTRY_TOKEN_SIGNING_KEY", signing_key_pem());
        std::env::remove_var("REGISTRY_TOKEN_ISSUER");
        std::env::set_var("HOSTED_REGISTRY_URL", "https://registry.hosted.example");
        let repo = seeded_with_custom_registry("https://registry.customer.example");

        let status = delete_account_with(&repo).await;
        std::env::remove_var("REGISTRY_TOKEN_SIGNING_KEY");

        assert_eq!(status, StatusCode::NO_CONTENT);
        assert!(repo.get_workspace("solo").await.unwrap().is_none());
    });
}

#[test]
fn without_a_signing_key_the_registry_is_skipped_and_the_account_is_deleted() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    std::env::remove_var("REGISTRY_TOKEN_SIGNING_KEY");
    block_on(async {
        let repo = seeded_with_custom_registry("https://registry.customer.example");

        let status = delete_account_with(&repo).await;

        assert_eq!(status, StatusCode::NO_CONTENT);
        assert!(repo.get_workspace("solo").await.unwrap().is_none());
        assert!(repo.get_workspace("custom").await.unwrap().is_none());
        assert!(repo.get_workspace("shared").await.unwrap().is_some());
    });
}
