---
"auth-service": minor
---

Add the owner-only reset route for workspace grants and audit fields on
revoke. `POST /v1/workspaces/{workspace_id}/grants/members/{member_id}/reset`
resets a custom member to default full access; revoked grant rows now record
who removed them (`removed_by`). OpenAPI schemas for grant request kinds,
actions, resources and environments are enum-typed, and workspace grant inputs
are validated (principal id characters, trimmed System ids, no repeated
environments). Refs fideslayer/auth-service#305.