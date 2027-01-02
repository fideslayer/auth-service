//! Account deletion calls the hosted registry before it deletes any local row, and a registry
//! failure never blocks it.

use std::sync::{atomic::Ordering, PoisonError};

use axum::http::StatusCode;

use super::{
    account_registry_fixtures::{
        delete_account_with, seeded_with_custom_registry, start_failing_registry, LogBuffer, USER,
    },
    registry_token::support::{block_on, signing_key_pem, ENV_LOCK},
};
use crate::workspaces::WorkspaceRepository;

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
        // One attempt, so no retry connections. The client may open a second connection for it.
        assert!((1..=2).contains(&hosted_connections.load(Ordering::SeqCst)));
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
