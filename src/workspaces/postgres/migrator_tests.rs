//! The migrator starts on a database that has an applied migration this build does not know.
use super::{
    connect::run_migrations,
    test_schema::{in_fresh_schema, record_applied_migration},
};

const LATER_RELEASE_VERSION: i64 = 202612190001;

#[tokio::test]
async fn the_migrator_starts_with_an_unknown_applied_migration() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
        record_applied_migration(&pool, LATER_RELEASE_VERSION, "later release").await;

        run_migrations(&pool)
            .await
            .expect("this build must start after a later release");
    })
    .await;
}

// Shows that the ignore flag, not the database state, lets the build start.
#[tokio::test]
async fn the_default_migrator_refuses_an_unknown_applied_migration() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
        record_applied_migration(&pool, LATER_RELEASE_VERSION, "later release").await;

        let result = sqlx::migrate!("./migrations").run(&pool).await;

        assert!(matches!(
            result,
            Err(sqlx::migrate::MigrateError::VersionMissing(
                LATER_RELEASE_VERSION
            ))
        ));
    })
    .await;
}
