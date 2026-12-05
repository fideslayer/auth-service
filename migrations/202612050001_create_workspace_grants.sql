-- One row per grant. Separate scopes stay separate rows, so they never merge
-- into a wider cross product of Systems and environments.
CREATE TABLE workspace_grants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    principal_kind TEXT NOT NULL CHECK (principal_kind IN ('person', 'agent', 'key')),
    principal_id TEXT NOT NULL,
    action TEXT NOT NULL CHECK (action IN ('view', 'create', 'edit', 'delete', 'approve')),
    resource_type TEXT NOT NULL CHECK (resource_type IN ('runs', 'flows', 'systems', 'reports', 'access')),
    systems JSONB NOT NULL DEFAULT '"*"' CHECK (
        systems = '"*"'::jsonb
        OR (jsonb_typeof(systems) = 'array' AND NOT (systems @? '$[*] ? (@.type() != "string")'))
    ),
    environments JSONB NOT NULL CHECK (
        jsonb_typeof(environments) = 'array'
        AND environments <> '[]'::jsonb
        AND NOT (environments @? '$[*] ? (@.type() != "string" || (@ != "production" && @ != "staging" && @ != "preview"))')
    ),
    created_by TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (action <> 'approve' OR resource_type = 'runs'),
    UNIQUE (workspace_id, principal_kind, principal_id, action, resource_type, systems, environments)
);

CREATE INDEX workspace_grants_principal_idx ON workspace_grants (workspace_id, principal_kind, principal_id);

-- A membership is DefaultFull until its first grant is set. Then it is Custom.
ALTER TABLE workspace_memberships
    ADD COLUMN permissions_mode TEXT NOT NULL DEFAULT 'default_full'
    CHECK (permissions_mode IN ('default_full', 'custom'));
