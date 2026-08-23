CREATE TABLE workspace_memberships (
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('owner', 'member')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (workspace_id, user_id)
);

CREATE INDEX workspace_memberships_user_id_idx ON workspace_memberships (user_id);
CREATE INDEX workspace_memberships_workspace_role_idx ON workspace_memberships (workspace_id, role);

INSERT INTO workspace_memberships (workspace_id, user_id, role)
SELECT id, created_by, 'owner' FROM workspaces
ON CONFLICT (workspace_id, user_id) DO NOTHING;

INSERT INTO workspace_memberships (workspace_id, user_id, role)
SELECT d.workspace_id, d.user_id, 'owner'
FROM user_default_workspaces d
ON CONFLICT (workspace_id, user_id) DO NOTHING;
