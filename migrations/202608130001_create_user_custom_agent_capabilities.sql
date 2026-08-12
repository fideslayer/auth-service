CREATE TABLE user_custom_agent_capability_profiles (
    user_id TEXT PRIMARY KEY,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE user_custom_agent_capabilities (
    user_id TEXT NOT NULL REFERENCES user_custom_agent_capability_profiles (user_id) ON DELETE CASCADE,
    capability TEXT NOT NULL CHECK (capability IN ('read', 'write')),
    PRIMARY KEY (user_id, capability)
);
