//! Shared test-schema helpers for the postgres workspace tests.
use sqlx::{postgres::PgConnectOptions, PgPool};
use std::{future::Future, str::FromStr};

// shortcut: skips without TEST_DATABASE_URL on a laptop; CI sets it and fails without it.
// The test runs in its own task, so a failed assert still drops its schema.
pub(in crate::workspaces::postgres) async fn in_fresh_schema<F, Fut>(test: F)
where
    F: FnOnce(PgPool) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        assert!(
            std::env::var("CI").is_err(),
            "CI must set TEST_DATABASE_URL"
        );
        eprintln!("skipped: TEST_DATABASE_URL is not set");
        return;
    };
    let schema = format!("test_{}", uuid::Uuid::new_v4().simple());
    let admin = PgPool::connect(&url).await.unwrap();
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&admin)
        .await
        .unwrap();
    let options = PgConnectOptions::from_str(&url)
        .unwrap()
        .options([("search_path", schema.as_str())]);
    let pool = PgPool::connect_with(options).await.unwrap();
    let outcome = tokio::spawn(test(pool.clone())).await;
    pool.close().await;
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
    if let Err(failure) = outcome {
        std::panic::resume_unwind(failure.into_panic());
    }
}

// Writes the row that sqlx writes when a build applies a migration, so the database looks
// like one a later release migrated. The checksum is never read for an unknown version.
pub(in crate::workspaces::postgres) async fn record_applied_migration(
    pool: &PgPool,
    version: i64,
    description: &str,
) {
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) VALUES ($1, $2, true, '\\x00'::bytea, 0)",
    )
    .bind(version)
    .bind(description)
    .execute(pool)
    .await
    .unwrap();
}
