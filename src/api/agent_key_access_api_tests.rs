//! Agents and keys through the request paths: `/v1/authorize` and the service check.
//! An agent is never wider than its person. A key acts only through its rows.

use super::agent_key_api_fixtures::{authorize, check, rows, seed_agent, seeded};
use super::support_tests::app_with_repository;
use crate::authorization::{
    grant_rules::PermissionsMode,
    grants::{Grant, GrantAction, GrantResource},
};

#[tokio::test]
async fn default_agent_gets_its_persons_access_and_no_more() {
    let repository = seeded();
    seed_agent(&repository, PermissionsMode::DefaultFull, Vec::new());
    let app = app_with_repository(repository);
    assert!(authorize(&app, "agent|maya", "view").await);
    assert!(authorize(&app, "agent|maya", "run").await);
    assert!(!authorize(&app, "agent|maya", "delete").await);
}

#[tokio::test]
async fn custom_agent_is_narrowed_by_its_rows_even_when_its_row_is_wider_than_its_person() {
    let repository = seeded();
    seed_agent(
        &repository,
        PermissionsMode::Custom,
        rows(
            GrantResource::Runs,
            &[GrantAction::View, GrantAction::Delete],
        ),
    );
    let app = app_with_repository(repository);
    assert!(authorize(&app, "agent|maya", "view").await);
    assert!(!authorize(&app, "agent|maya", "run").await);
    assert!(!authorize(&app, "agent|maya", "delete").await);
}

#[tokio::test]
async fn custom_agent_with_no_rows_is_denied_on_both_paths() {
    let repository = seeded();
    seed_agent(&repository, PermissionsMode::Custom, Vec::new());
    let app = app_with_repository(repository);
    assert!(!authorize(&app, "agent|maya", "view").await);
    assert!(!check(&app, "agent|maya", "read").await);
}

#[tokio::test]
async fn key_acts_only_through_its_rows_on_both_paths() {
    let repository = seeded();
    // The resource-free service check needs rows on every content type.
    let view_everything: Vec<Grant> = [
        GrantResource::Runs,
        GrantResource::Flows,
        GrantResource::Systems,
        GrantResource::Reports,
    ]
    .into_iter()
    .flat_map(|resource| rows(resource, &[GrantAction::View]))
    .collect();
    repository.seed_key_grants("shared", "key|ci", view_everything);
    let app = app_with_repository(repository);
    assert!(authorize(&app, "key|ci", "view").await);
    assert!(!authorize(&app, "key|ci", "run").await);
    assert!(check(&app, "key|ci", "read").await);
    assert!(!check(&app, "key|ci", "write").await);
}

#[tokio::test]
async fn unknown_subject_and_person_decisions_do_not_change() {
    let app = app_with_repository(seeded());
    assert!(!authorize(&app, "key|nobody", "view").await);
    assert!(!check(&app, "agent|nobody", "read").await);
    assert!(authorize(&app, "auth0|owner", "delete").await);
    assert!(authorize(&app, "auth0|maya", "run").await);
    assert!(!authorize(&app, "auth0|maya", "delete").await);
}
