CREATE TABLE workspace_grants (
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    principal_kind TEXT NOT NULL CHECK (principal_kind IN ('person', 'agent', 'key')),
    principal_id TEXT NOT NULL,
    action TEXT NOT NULL CHECK (action IN ('view', 'create', 'edit', 'delete', 'approve')),
    resource_type TEXT NOT NULL CHECK (resource_type IN ('runs', 'flows', 'systems', 'reports', 'access')),
    systems JSONB NOT NULL DEFAULT '"*"' CHECK (systems = '"*"'::jsonb OR jsonb_typeof(systems) = 'array'),
    environments JSONB NOT NULL CHECK (jsonb_typeof(environments) = 'array'),
    created_by TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (workspace_id, principal_kind, principal_id, action, resource_type),
    CHECK (action <> 'approve' OR resource_type = 'runs')
);

CREATE INDEX workspace_grants_principal_idx ON workspace_grants (workspace_id, principal_kind, principal_id);
