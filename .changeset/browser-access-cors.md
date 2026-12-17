---
"auth-service": minor
---

Browsers can call the workspace read and registry-URL endpoints, and `POST /v1/workspaces/{workspace_id}/registry-token`, with the user's bearer token alone. `GET /v1/workspaces`, `GET /v1/workspaces/{workspace_id}`, `PUT /v1/workspaces/{workspace_id}/registry-url` and `POST /v1/workspaces/{workspace_id}/registry-token` no longer need `x-auth-service-key`. Membership and owner checks are unchanged. Adds CORS for the origins in `WEB_CORS_ALLOWED_ORIGINS` (comma-separated, exact origins). Unset allows none.
