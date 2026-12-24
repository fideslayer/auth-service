-- Expand step for invitation state and expiry. The version before 202612190001 claims
-- and re-invites through `workspace_invitations` and knows no state or expiry. While it
-- still runs (rollout or rollback), it must never claim a revoked, accepted or expired
-- invite. So the rows move to `workspace_invitation_records`, and
-- `workspace_invitations` becomes a view that every earlier version can still use:
-- - That version's claim is its only DELETE. A rule turns it into a delete of usable
--   rows only.
-- - Its re-invite is an upsert. A trigger renews the row, as the current version does.
-- The view shows every row and column, because PostgreSQL 17 refuses an upsert whose
-- conflicting row the view hides, and versions after 202612190001 write the new
-- columns. It keeps `xmax` because both upserts return `xmax = 0`.
-- Contract step, once no such version can run: drop the view, the rule and the trigger.
ALTER TABLE workspace_invitations RENAME TO workspace_invitation_records;

CREATE VIEW workspace_invitations AS
    SELECT workspace_id, email, role, invited_by, created_at, state, expires_at,
        accepted_at, revoked_at, xmax
    FROM workspace_invitation_records;

CREATE RULE workspace_invitations_claim_usable_only AS
    ON DELETE TO workspace_invitations DO INSTEAD
    DELETE FROM workspace_invitation_records AS r
    WHERE r.workspace_id = OLD.workspace_id AND r.email = OLD.email
      AND r.state = 'pending' AND r.expires_at > NOW()
    RETURNING r.workspace_id, r.email, r.role, r.invited_by, r.created_at, r.state,
        r.expires_at, r.accepted_at, r.revoked_at, r.xmax;

-- That version re-invites by setting `created_at` only. Give the row the same fresh
-- 7-day pending state that a re-invite from the current version gives it.
CREATE FUNCTION workspace_invitation_legacy_reinvite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.created_at IS DISTINCT FROM OLD.created_at AND NEW.expires_at = OLD.expires_at THEN
        NEW.state := 'pending';
        NEW.expires_at := NEW.created_at + INTERVAL '7 days';
        NEW.accepted_at := NULL;
        NEW.revoked_at := NULL;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER workspace_invitation_legacy_reinvite
    BEFORE UPDATE ON workspace_invitation_records
    FOR EACH ROW EXECUTE FUNCTION workspace_invitation_legacy_reinvite();
