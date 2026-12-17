-- NULL means the hosted registry. The API validates the value before it is written.
ALTER TABLE workspaces
    ADD COLUMN registry_url TEXT
    CHECK (registry_url IS NULL OR registry_url LIKE 'https://%');
