//! The invitation store on the schema every migration produced, including the ones
//! this release adds.
use crate::workspaces::postgres::{
    connect::run_migrations, invitations::test_support::in_fresh_schema,
    PostgresWorkspaceRepository,
};
use crate::workspaces::{
    invitations::invitation_expiry, WorkspaceInvitation, WorkspaceRepository, WorkspaceRole,
};
use jiff::Timestamp;
use sqlx::PgPool;

// Logs one row per statement that deletes invitations. Each row is one database call.
const STATEMENT_LOG: &str = "CREATE TABLE statement_log (table_name TEXT NOT NULL);
CREATE FUNCTION log_statement() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN INSERT INTO statement_log VALUES (TG_TABLE_NAME); RETURN NULL; END $$;
CREATE TRIGGER log_invitation_delete AFTER DELETE ON workspace_invitation_records FOR EACH STATEMENT EXECUTE FUNCTION log_statement();";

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
        expires_at: invitation_expiry(Timestamp::now()),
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

// Every migration ran, so this is the schema the service meets in production.
#[tokio::test]
async fn invites_and_claims_on_the_migrated_schema() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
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
        sqlx::query("WITH w AS (INSERT INTO workspaces (id, name, created_by) SELECT 'w' || g, 'W', 'owner' FROM generate_series(1, 120) AS g RETURNING id) INSERT INTO workspace_invitation_records (workspace_id, email, role, invited_by) SELECT id, 'a@example.com', 'member', 'owner' FROM w")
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
