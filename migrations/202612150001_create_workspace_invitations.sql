-- A pending invitation keyed by normalized email. It becomes a membership when a
-- user with that verified email signs in. Removing the workspace removes its invitations.
CREATE TABLE workspace_invitations (
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    email TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'member')),
    invited_by TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (workspace_id, email)
);

CREATE INDEX workspace_invitations_email_idx ON workspace_invitations (email);
