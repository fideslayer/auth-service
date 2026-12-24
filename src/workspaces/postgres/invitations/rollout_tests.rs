//! Earlier versions still run during a rollout or a rollback. These tests run their SQL,
//! copied verbatim, against the current schema.
use super::rollout_sql::{DEVELOP_CLAIM, DEVELOP_UPSERT, OLD_CLAIM, OLD_UPSERT};
use crate::{timestamps::offset_from, workspaces::invitations::invitation_expiry};
use sqlx::{postgres::PgConnectOptions, PgPool};
use std::str::FromStr;

// shortcut: skips without TEST_DATABASE_URL on a laptop; CI sets it and fails without it.
// The test runs in its own task, so a failed assert still drops its schema.
pub(super) async fn in_migrated_schema<F, Fut>(test: F)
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

pub(super) async fn claim(sql: &str, pool: &PgPool, email: &str, user: &str) -> Vec<String> {
    sqlx::query_scalar(sql)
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
        assert_eq!(
            claim(OLD_CLAIM, &pool, "a@x.io", "ua").await,
            vec!["pending"]
        );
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

#[tokio::test]
async fn the_version_with_expiry_still_invites_and_claims_through_the_view() {
    in_migrated_schema(|pool| async move {
        let inserted: bool = sqlx::query_scalar(DEVELOP_UPSERT)
            .bind("pending")
            .bind("new@x.io")
            .bind("member")
            .bind("u1")
            .bind(offset_from(invitation_expiry(jiff::Timestamp::now())).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(inserted);
        let claimed = claim(DEVELOP_CLAIM, &pool, "a@x.io", "ua").await;
        assert_eq!(claimed, vec!["pending"]);
    })
    .await;
}
