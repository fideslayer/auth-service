//! The invitation store on both schemas: before and after 202612190001.
use super::{
    connect::run_migrations,
    test_schema::{in_fresh_schema, record_applied_migration},
    PostgresWorkspaceRepository,
};
use crate::workspaces::{WorkspaceInvitation, WorkspaceRepository, WorkspaceRole};
use jiff::Timestamp;
use sqlx::PgPool;

// The 202612190001 migration, copied here because it is not under migrations/ in this release.
const EXPAND_202612190001: &str = "ALTER TABLE workspace_invitations
    ADD COLUMN state TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'accepted', 'revoked')),
    ADD COLUMN expires_at TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '7 days',
    ADD COLUMN accepted_at TIMESTAMPTZ,
    ADD COLUMN revoked_at TIMESTAMPTZ;";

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

// One claim call returns every invitation, so the number of calls does not grow with the count.
#[tokio::test]
async fn claims_a_hundred_and_twenty_invitations_in_one_call() {
    in_fresh_schema(|pool| async move {
        run_migrations(&pool).await.unwrap();
        sqlx::query("INSERT INTO workspaces (id, name, created_by) SELECT 'w' || g, 'W', 'owner' FROM generate_series(1, 120) AS g")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO workspace_invitations (workspace_id, email, role, invited_by) SELECT 'w' || g, 'a@example.com', 'member', 'owner' FROM generate_series(1, 120) AS g")
            .execute(&pool)
            .await
            .unwrap();
        let repo = PostgresWorkspaceRepository { pool };

        let claimed = repo.claim_invitations("a@example.com", "u").await.unwrap();

        assert_eq!(claimed.len(), 120);
    })
    .await;
}
