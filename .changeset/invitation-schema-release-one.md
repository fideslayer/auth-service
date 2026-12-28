---
"auth-service": patch
---

Invitations work on a database that has no invitation state or expiry columns. `POST /v1/workspaces/{workspace_id}/memberships` with an `email` works as before and returns no `expires_at`. This release does not store or enforce an expiry: an invitation does not expire, and a login claims it. The service also starts on a database that has migrations it does not know, so a rollback from a later release starts.
