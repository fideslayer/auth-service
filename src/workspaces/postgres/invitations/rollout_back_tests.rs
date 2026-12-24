//! The way back from 202612240001 keeps every row, and develop's build before it
//! (bc71a3d) works again.
use super::rollout_sql::DEVELOP_CLAIM;
use super::rollout_tests::{claim, in_migrated_schema};

#[tokio::test]
async fn the_way_back_keeps_every_invite_for_the_version_before_the_view() {
    in_migrated_schema(|pool| async move {
        sqlx::raw_sql(include_str!("rollout_back.sql"))
            .execute(&pool)
            .await
            .unwrap();
        let kept: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM workspace_invitations")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(kept, 3);
        assert_eq!(
            claim(DEVELOP_CLAIM, &pool, "a@x.io", "ua").await,
            vec!["pending"]
        );
    })
    .await;
}
