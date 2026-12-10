-- One row per grant. Separate scopes stay separate rows, so they never merge
-- into a wider cross product of Systems and environments.
CREATE TABLE workspace_grants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    principal_kind TEXT NOT NULL CHECK (principal_kind IN ('person', 'agent', 'key')),
    principal_id TEXT NOT NULL,
    -- The member a person grant belongs to. Removing the membership removes these
    -- rows. Agent and key rows store no person: agent_permission_modes is the only
    -- agent-to-person link, and keys belong to no member.
    member_user_id TEXT,
    action TEXT NOT NULL CHECK (action IN ('view', 'create', 'edit', 'delete', 'approve')),
    resource_type TEXT NOT NULL CHECK (resource_type IN ('runs', 'flows', 'systems', 'reports', 'access')),
    systems JSONB NOT NULL DEFAULT '"*"' CHECK (
        systems = '"*"'::jsonb
        OR (jsonb_typeof(systems) = 'array' AND systems <> '[]'::jsonb AND NOT (systems @? '$[*] ? (@.type() != "string")'))
    ),
    environments JSONB NOT NULL CHECK (
        jsonb_typeof(environments) = 'array'
        AND environments <> '[]'::jsonb
        AND NOT (environments @? '$[*] ? (@.type() != "string" || (@ != "production" && @ != "staging" && @ != "preview"))')
    ),
    created_by TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (action <> 'approve' OR resource_type = 'runs'),
    CHECK (principal_kind <> 'person' OR member_user_id IS NOT NULL),
    CHECK (principal_kind = 'person' OR member_user_id IS NULL),
    CHECK (principal_kind <> 'person' OR principal_id = member_user_id),
    FOREIGN KEY (workspace_id, member_user_id)
        REFERENCES workspace_memberships (workspace_id, user_id) ON DELETE CASCADE,
    UNIQUE (workspace_id, principal_kind, principal_id, action, resource_type, systems, environments)
);

CREATE INDEX workspace_grants_principal_idx ON workspace_grants (workspace_id, principal_kind, principal_id);

-- Sort and de-duplicate the System and environment arrays, so the UNIQUE
-- constraint compares the same scope the same way.
CREATE FUNCTION workspace_grants_normalize() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF jsonb_typeof(NEW.systems) = 'array' THEN
        NEW.systems := COALESCE((
            SELECT jsonb_agg(to_jsonb(v) ORDER BY v)
            FROM (SELECT DISTINCT jsonb_array_elements_text(NEW.systems) AS v) AS s
        ), '[]'::jsonb);
    END IF;
    IF jsonb_typeof(NEW.environments) = 'array' THEN
        NEW.environments := COALESCE((
            SELECT jsonb_agg(to_jsonb(v) ORDER BY v)
            FROM (SELECT DISTINCT jsonb_array_elements_text(NEW.environments) AS v) AS s
        ), '[]'::jsonb);
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER workspace_grants_normalize_scope
    BEFORE INSERT OR UPDATE ON workspace_grants
    FOR EACH ROW EXECUTE FUNCTION workspace_grants_normalize();

-- An agent's mode: default follows its person's access, custom uses its rows.
-- Removing the person's membership removes the agent mode too.
CREATE TABLE agent_permission_modes (
    workspace_id TEXT NOT NULL,
    agent_principal_id TEXT NOT NULL,
    person_user_id TEXT NOT NULL,
    mode TEXT NOT NULL CHECK (mode IN ('default', 'custom')),
    PRIMARY KEY (workspace_id, agent_principal_id),
    FOREIGN KEY (workspace_id, person_user_id)
        REFERENCES workspace_memberships (workspace_id, user_id) ON DELETE CASCADE
);

-- Removing an agent's mode row (directly, or through the person's membership
-- cascade) removes that agent's grant rows too.
CREATE FUNCTION agent_permission_modes_cleanup() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM workspace_grants
    WHERE workspace_id = OLD.workspace_id
      AND principal_kind = 'agent'
      AND principal_id = OLD.agent_principal_id;
    RETURN OLD;
END
$$;

CREATE TRIGGER agent_permission_modes_cleanup
    AFTER DELETE ON agent_permission_modes
    FOR EACH ROW EXECUTE FUNCTION agent_permission_modes_cleanup();

-- A membership is DefaultFull until its first grant is set. Then it is Custom.
ALTER TABLE workspace_memberships
    ADD COLUMN permissions_mode TEXT NOT NULL DEFAULT 'default_full'
    CHECK (permissions_mode IN ('default_full', 'custom'));
