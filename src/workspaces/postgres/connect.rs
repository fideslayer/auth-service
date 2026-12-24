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
    migrator.run(pool).await
}
