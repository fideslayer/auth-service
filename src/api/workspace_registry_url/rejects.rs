use axum::http::StatusCode;
use serde_json::json;
use tower::ServiceExt;

use crate::{api::support_tests::app_with_repository, workspaces::WorkspaceRepository};

use super::workspace_registry_url_tests::{put_registry_url, seeded_repository};

#[tokio::test]
async fn rejects_urls_that_are_not_plain_https_origins() {
    let repository = seeded_repository();
    let app = app_with_repository(repository.clone());
    let rejected = [
        "http://registry.example.com",
        "registry.example.com",
        "ftp://registry.example.com",
        "https://user:secret@registry.example.com",
        "https://registry.example.com?x=1",
        "https://registry.example.com#top",
        "https://registry.example.com/a/../b",
        "https://registry.example.com/./a",
        "https://registry.example.com\\evil",
        "https://registry.example.com/%2e%2e/admin",
        "https://registry.example.com/a%2Fb",
        "https://",
    ];
    for value in rejected {
        let response = app
            .clone()
            .oneshot(put_registry_url("auth0|owner", json!(value)))
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "accepted {value}"
        );
    }
    let stored = repository.get_workspace("one").await.unwrap().unwrap();
    assert_eq!(stored.registry_url, None);
}
