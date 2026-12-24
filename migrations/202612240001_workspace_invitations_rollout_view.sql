-- Expand step for invitation state and expiry. The version before 202612190001 claims
-- and re-invites through `workspace_invitations` and knows no state or expiry. While it
-- still runs (rollout or rollback), it must never see a revoked, accepted or expired
-- invite as usable. So the rows move to `workspace_invitation_records`, and
-- `workspace_invitations` becomes a view of the usable rows only. The view keeps `xmax`
-- because that version's upsert returns `xmax = 0`.
-- Contract step, once no such version can run: drop the view and the trigger.
ALTER TABLE workspace_invitations RENAME TO workspace_invitation_records;

CREATE VIEW workspace_invitations AS
    SELECT workspace_id, email, role, invited_by, created_at, xmax
    FROM workspace_invitation_records
    WHERE state = 'pending' AND expires_at > NOW();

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
