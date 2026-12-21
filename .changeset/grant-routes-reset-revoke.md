---
"auth-service": minor
---

Add the owner-only reset route for workspace grants and audit fields on revoke. `POST /v1/workspaces/{workspace_id}/members/{user_id}/reset-access` resets a custom member to default full access and removes its person rows. Revoked grant rows log who removed them (`removed_by`); no stored column records it yet. OpenAPI schemas for grant request kinds, actions, resources and environments are enum-typed, and workspace grant inputs are validated (principal id characters, trimmed System ids, no repeated environments).

BREAKING for the client crate: `GrantRequest` fields `action`, `environments`, `principal_kind` and `resource_type` change from `String` to enums. Callers that pass strings must switch to the enum values. Refs fideslayer/auth-service#305.
