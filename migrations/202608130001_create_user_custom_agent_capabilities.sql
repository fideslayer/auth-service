CREATE TABLE user_custom_agent_capabilities (
    user_id TEXT NOT NULL,
    capability TEXT NOT NULL CHECK (capability IN ('read', 'write')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, capability)
);
