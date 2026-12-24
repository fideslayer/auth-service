//! Fixtures of the account deletion tests that call a registry: a failing registry, seeded
//! workspaces, the request, and a log buffer.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

use axum::http::{Request, StatusCode};
use tokio::net::TcpListener;
use tower::ServiceExt;

use super::{
    router,
    support_tests::{settings, valid_claims, SERVICE_KEY},
    tokens_tests::token,
};
use crate::{
    config::{IdpUserDeletion, Settings},
    user_capabilities::InMemoryUserCapabilityRepository,
    workspaces::{InMemoryWorkspaceRepository, Workspace, WorkspaceMembership, WorkspaceRole},
};

pub(super) const USER: &str = "auth0|integration";

/// Accepts connections and closes them, so every request to it fails. Returns its `https` URL
/// (the settings require `https`; the TLS handshake never completes) and its connection count.
pub(super) async fn start_failing_registry() -> (String, Arc<AtomicUsize>) {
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

pub(super) fn workspace_row(id: &str, registry_url: Option<&str>) -> Workspace {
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
pub(super) fn seeded_with_custom_registry(
    custom_registry: &str,
) -> Arc<InMemoryWorkspaceRepository> {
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

pub(super) async fn delete_account_with(repo: &Arc<InMemoryWorkspaceRepository>) -> StatusCode {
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
pub(crate) struct LogBuffer(pub(crate) Arc<Mutex<Vec<u8>>>);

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
