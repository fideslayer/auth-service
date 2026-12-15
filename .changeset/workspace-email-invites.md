---
"auth-service": minor
---

`POST /v1/workspaces/{workspace_id}/memberships` now accepts `email` as an alternative to `user_id`. An email creates a pending invitation, and the invitation becomes a membership when a user with that verified email signs in. `POST /v1/workspaces/default` also claims pending invitations before it provisions a default workspace.
