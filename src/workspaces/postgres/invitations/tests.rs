//! The invitation store on both schemas, and the test schema helpers that connect.rs also uses.
use crate::workspaces::postgres::{connect::run_migrations, PostgresWorkspaceRepository};
use crate::workspaces::{WorkspaceInvitation, WorkspaceRepository, WorkspaceRole};
use jiff::Timestamp;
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

// The 202612190001 migration, copied here because it is not under migrations/ in this release.
const EXPAND_202612190001: &str = "ALTER TABLE workspace_invitations
    ADD COLUMN state TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'accepted', 'revoked')),
    ADD COLUMN expires_at TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '7 days',
    ADD COLUMN accepted_at TIMESTAMPTZ,
    ADD COLUMN revoked_at TIMESTAMPTZ;";

// Logs one row per statement that deletes invitations. Each row is one database call.
const STATEMENT_LOG: &str = "CREATE TABLE statement_log (table_name TEXT NOT NULL);
CREATE FUNCTION log_statement() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN INSERT INTO statement_log VALUES (TG_TABLE_NAME); RETURN NULL; END $$;
CREATE TRIGGER log_invitation_delete AFTER DELETE ON workspace_invitations FOR EACH STATEMENT EXECUTE FUNCTION log_statement();";

async fn seed_workspace(pool: &PgPool, id: &str) {
    sqlx::query("INSERT INTO workspaces (id, name, created_by) VALUES ($1, 'W', 'owner')")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

fn invitation(workspace_id: &str) -> WorkspaceInvitation {
    WorkspaceInvitation {
        workspace_id: workspace_id.into(),
        email: "a@example.com".into(),
        role: WorkspaceRole::Member,
        invited_by: "owner".into(),
        expires_at: Timestamp::now(),
    }
}

async fn invites_and_claims(pool: PgPool) {
    seed_workspace(&pool, "w").await;
    let repo = PostgresWorkspaceRepository { pool };

    assert!(repo.upsert_invitation(invitation("w")).await.unwrap());
    let claimed = repo.claim_invitations("a@example.com", "u").await.unwrap();

    assert_eq!(claimed, vec!["w".to_string()]);
    assert!(repo.get_membership("w", "u").await.unwrap().is_some());
}

#[tokio::test]
async fn invites_and_claims_on_the_schema_without_the_expiry_columns() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
        invites_and_claims(pool).await;
    })
    .await;
}

#[tokio::test]
async fn invites_and_claims_on_the_schema_with_the_expiry_columns() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
        sqlx::raw_sql(EXPAND_202612190001)
            .execute(&pool)
            .await
            .unwrap();
        record_applied_migration(&pool, 202612190001, "workspace invitation state and expiry")
            .await;
        invites_and_claims(pool).await;
    })
    .await;
}

// One claim call returns every invitation. The statement log counts the database calls:
// the claim is one DELETE statement, so the count stays at 1 as the invitations grow.
#[tokio::test]
async fn claims_a_hundred_and_twenty_invitations_in_one_call() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
        sqlx::query("WITH w AS (INSERT INTO workspaces (id, name, created_by) SELECT 'w' || g, 'W', 'owner' FROM generate_series(1, 120) AS g RETURNING id) INSERT INTO workspace_invitations (workspace_id, email, role, invited_by) SELECT id, 'a@example.com', 'member', 'owner' FROM w")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::raw_sql(STATEMENT_LOG).execute(&pool).await.unwrap();
        let repo = PostgresWorkspaceRepository { pool: pool.clone() };

        let claimed = repo.claim_invitations("a@example.com", "u").await.unwrap();

        let (calls, memberships): (i64, i64) = sqlx::query_as("SELECT (SELECT count(*) FROM statement_log), (SELECT count(*) FROM workspace_memberships)")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(claimed.len(), 120);
        assert_eq!(memberships, 120);
        assert_eq!(calls, 1, "one DELETE statement, whatever the invitation count");
    })
    .await;
}
