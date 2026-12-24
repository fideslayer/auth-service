//! The version before invitation state and expiry still runs during a rollout or a
//! rollback. These tests run its SQL, copied verbatim, against the current schema.
use sqlx::{postgres::PgConnectOptions, PgPool};
use std::str::FromStr;

const OLD_UPSERT: &str = "INSERT INTO workspace_invitations (workspace_id, email, role, invited_by) VALUES ($1, $2, $3, $4) ON CONFLICT (workspace_id, email) DO UPDATE SET role = EXCLUDED.role, invited_by = EXCLUDED.invited_by, created_at = NOW() RETURNING (xmax = 0) AS inserted";

const OLD_CLAIM: &str = "WITH claimed AS (
         DELETE FROM workspace_invitations AS i
         USING workspaces AS w
         WHERE w.id = i.workspace_id AND w.archived_at IS NULL AND i.email = $1
         RETURNING i.workspace_id, i.role
     ),
     added AS (
         INSERT INTO workspace_memberships (workspace_id, user_id, role)
         SELECT workspace_id, $2::text, role FROM claimed
         ON CONFLICT (workspace_id, user_id) DO NOTHING
     )
     SELECT workspace_id FROM claimed";

// shortcut: skips without TEST_DATABASE_URL on a laptop; CI sets it and fails without it.
// The test runs in its own task, so a failed assert still drops its schema.
async fn in_migrated_schema<F, Fut>(test: F)
where
    F: FnOnce(PgPool) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + Send,
{
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        assert!(
            std::env::var("CI").is_err(),
            "CI must set TEST_DATABASE_URL"
        );
        eprintln!("skipped: TEST_DATABASE_URL is not set");
        return;
    };
    let schema = format!("rollout_{}", uuid::Uuid::new_v4().simple());
    let admin = PgPool::connect(&url).await.unwrap();
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&admin)
        .await
        .unwrap();
    let options = PgConnectOptions::from_str(&url)
        .unwrap()
        .options([("search_path", schema.as_str())]);
    let outcome = tokio::spawn(async move { test(seeded(options).await).await }).await;
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&admin)
        .await
        .unwrap();
    if let Err(failure) = outcome {
        std::panic::resume_unwind(failure.into_panic());
    }
}

async fn seeded(options: PgConnectOptions) -> PgPool {
    let pool = PgPool::connect_with(options).await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    sqlx::query("INSERT INTO workspaces (id, name, created_by) VALUES ('revoked', 'R', 'u0'), ('expired', 'E', 'u0'), ('pending', 'P', 'u0')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO workspace_invitation_records (workspace_id, email, role, invited_by, state, revoked_at, expires_at) VALUES
        ('revoked', 'a@x.io', 'owner', 'u0', 'revoked', NOW(), NOW() + INTERVAL '7 days'),
        ('expired', 'a@x.io', 'owner', 'u0', 'pending', NULL, NOW() - INTERVAL '1 second'),
        ('pending', 'a@x.io', 'member', 'u0', 'pending', NULL, NOW() + INTERVAL '7 days')")
        .execute(&pool)
        .await
        .unwrap();
    pool
}

async fn old_claim(pool: &PgPool, email: &str, user: &str) -> Vec<String> {
    sqlx::query_scalar(OLD_CLAIM)
        .bind(email)
        .bind(user)
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn old_upsert(pool: &PgPool, workspace: &str, email: &str) -> bool {
    sqlx::query_scalar(OLD_UPSERT)
        .bind(workspace)
        .bind(email)
        .bind("member")
        .bind("u1")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_old_version_never_claims_a_revoked_or_expired_invite() {
    in_migrated_schema(|pool| async move {
        assert_eq!(old_claim(&pool, "a@x.io", "ua").await, vec!["pending"]);
        let memberships: Vec<String> = sqlx::query_scalar(
            "SELECT workspace_id FROM workspace_memberships WHERE user_id = 'ua'",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(memberships, vec!["pending"]);
        let kept: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM workspace_invitation_records")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(kept, 2, "the revoked and the expired rows stay");
    })
    .await;
}

#[tokio::test]
async fn an_old_version_reinvite_renews_a_revoked_or_expired_invite() {
    in_migrated_schema(|pool| async move {
    assert!(old_upsert(&pool, "pending", "new@x.io").await, "a new row");
    assert!(!old_upsert(&pool, "revoked", "a@x.io").await);
    assert!(!old_upsert(&pool, "expired", "a@x.io").await);
    let live: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM workspace_invitation_records WHERE state = 'pending' AND revoked_at IS NULL AND expires_at > NOW() + INTERVAL '6 days'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(live, 4);
    let mut claimed = super::claim_invitations(&pool, "a@x.io", "ua")
        .await
        .unwrap();
    claimed.sort();
    assert_eq!(claimed, vec!["expired", "pending", "revoked"]);
    })
    .await;
}
