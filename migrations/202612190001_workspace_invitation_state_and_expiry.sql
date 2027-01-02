-- An invitation lives 7 days and has a state. `expired` is not stored: a pending row
-- whose `expires_at` has passed counts as expired. Rows that exist today get the same
-- 7 days, counted from the migration.
ALTER TABLE workspace_invitations
    ADD COLUMN state TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'accepted', 'revoked')),
    ADD COLUMN expires_at TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '7 days',
    ADD COLUMN accepted_at TIMESTAMPTZ,
    ADD COLUMN revoked_at TIMESTAMPTZ;
