# Internal workspace action checks

`POST /v1/service/workspace-actions/check` is a private service-authenticated
endpoint for callers that have already cryptographically verified a subject.
It accepts `subject_id`, `workspace_id`, and an existing WorkspaceAction value,
and returns `{ "allow": true | false }`. The internal service credential is
mandatory; do not expose it to browser or MCP clients.

This endpoint is not a replacement for external bearer-token verification.
Registry uses it only after validating both the Gateway service credential and
its signed identity assertion. Subject IDs must be the `user_id` returned by
Auth Service verification, not a separately mapped identity.

Authorization reads the current workspace and membership records. Missing or
archived workspaces and absent memberships deny. Existing member/owner action
policy is reused; no caller-supplied role, scope, or allow decision is trusted.
Browser authorization and `/v1/authorize` remain unchanged.
