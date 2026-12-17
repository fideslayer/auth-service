---
"auth-service": minor
---

Workspace email invitations now send an invitation email through Resend when `RESEND_API_KEY` is set. The `POST /v1/workspaces/{workspace_id}/memberships` response adds `email_delivery` (`sent`, `skipped` or `failed`). A re-invite of the same email sends no new email.
