---
"auth-service": patch
---

Invitations work on a database that has no invitation state or expiry columns. `POST /v1/workspaces/{workspace_id}/memberships` with an `email` still returns `expires_at`, but this release does not store or enforce it: an invitation does not expire in this release, and a login claims it whatever its `expires_at`. The service also starts on a database that has migrations it does not know, so a rollback from a later release starts.
