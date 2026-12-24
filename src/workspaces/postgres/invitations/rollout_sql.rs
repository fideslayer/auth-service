//! SQL of earlier versions, copied verbatim, for the rollout tests.
//! `OLD_*`: before 202612190001 (main at f56d2f9). `DEVELOP_*`: after it, before
//! 202612240001 (develop at bc71a3d).

pub(super) const OLD_UPSERT: &str = "INSERT INTO workspace_invitations (workspace_id, email, role, invited_by) VALUES ($1, $2, $3, $4) ON CONFLICT (workspace_id, email) DO UPDATE SET role = EXCLUDED.role, invited_by = EXCLUDED.invited_by, created_at = NOW() RETURNING (xmax = 0) AS inserted";

pub(super) const OLD_CLAIM: &str = "WITH claimed AS (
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

pub(super) const DEVELOP_UPSERT: &str = "INSERT INTO workspace_invitations (workspace_id, email, role, invited_by, expires_at) VALUES ($1, $2, $3, $4, $5) ON CONFLICT (workspace_id, email) DO UPDATE SET role = EXCLUDED.role, invited_by = EXCLUDED.invited_by, created_at = NOW(), expires_at = EXCLUDED.expires_at, state = 'pending', accepted_at = NULL, revoked_at = NULL RETURNING (xmax = 0) AS inserted";

pub(super) const DEVELOP_CLAIM: &str = "WITH claimed AS (
         DELETE FROM workspace_invitations AS i
         USING workspaces AS w
         WHERE w.id = i.workspace_id AND w.archived_at IS NULL AND i.email = $1
           AND i.state = 'pending' AND i.expires_at > NOW()
         RETURNING i.workspace_id, i.role
     ),
     added AS (
         INSERT INTO workspace_memberships (workspace_id, user_id, role)
         SELECT workspace_id, $2::text, role FROM claimed
         ON CONFLICT (workspace_id, user_id) DO NOTHING
     )
     SELECT workspace_id FROM claimed";
