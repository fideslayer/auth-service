use sqlx::{postgres::PgPoolOptions, PgPool};

use super::PostgresWorkspaceRepository;
use crate::{config::Settings, error::ServiceError};

impl PostgresWorkspaceRepository {
    pub async fn connect(settings: &Settings) -> Result<Self, ServiceError> {
        let pool = PgPoolOptions::new().connect(&settings.database_url).await?;
        run_migrations(&pool).await?;
        Ok(Self { pool })
    }
}

// Ignore applied migrations this build does not know: a later release may have migrated the database.
pub(super) async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    warn_on_unknown_applied_migrations(pool, &migrator).await?;
    migrator.run(pool).await
}

// An operator sees that this build runs on a schema a newer release migrated.
async fn warn_on_unknown_applied_migrations(
    pool: &PgPool,
    migrator: &sqlx::migrate::Migrator,
) -> Result<(), sqlx::Error> {
    let table_exists: bool =
        sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
            .fetch_one(pool)
            .await?;
    if !table_exists {
        return Ok(());
    }
    let applied: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(pool)
            .await?;
    let unknown: Vec<i64> = applied
        .into_iter()
        .filter(|version| migrator.iter().all(|known| known.version != *version))
        .collect();
    if !unknown.is_empty() {
        tracing::warn!(
            ?unknown,
            "database has applied migrations this build does not know; the build runs on a newer schema"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::run_migrations;
    use crate::workspaces::postgres::invitations::test_support::{
        in_fresh_schema, record_applied_migration,
    };

    const LATER_RELEASE_VERSION: i64 = 299912310001;

    // The migrator starts on a database that has an applied migration this build does not know.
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

    #[derive(Clone, Default)]
    struct Captured(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for Captured {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    // The current-thread test runtime runs the spawned test task on this thread, so the guard sees its logs.
    #[tokio::test]
    async fn the_migrator_warns_with_the_unknown_applied_versions() {
        let captured = Captured::default();
        let writer = captured.clone();
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_writer(move || writer.clone())
                .with_ansi(false)
                .finish(),
        );
        in_fresh_schema(|pool| async move {
            run_migrations(&pool).await.unwrap();
            record_applied_migration(&pool, LATER_RELEASE_VERSION, "later release").await;

            // A parallel test without a subscriber can register the warning first, and tracing then
            // caches it as disabled. Register it here, then rebuild the cache for this subscriber.
            run_migrations(&pool).await.unwrap();
            tracing::callsite::rebuild_interest_cache();
            run_migrations(&pool).await.unwrap();
        })
        .await;

        let log = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
        if std::env::var("TEST_DATABASE_URL").is_ok() {
            assert!(log.contains("WARN"), "{log}");
            assert!(log.contains("[299912310001]"), "{log}");
        }
    }
}
