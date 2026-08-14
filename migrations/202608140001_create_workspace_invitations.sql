CREATE TABLE workspace_invitations (
    id UUID PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    email TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'member')),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'accepting', 'accepted', 'revoked', 'expired')),
    created_by TEXT NOT NULL,
    accepted_by TEXT,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX workspace_invitations_workspace_id_idx ON workspace_invitations (workspace_id, created_at DESC);
CREATE INDEX workspace_invitations_pending_email_idx ON workspace_invitations (email) WHERE status = 'pending';
