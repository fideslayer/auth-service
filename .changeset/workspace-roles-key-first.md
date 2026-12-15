---
"auth-service": patch
---

`POST /v1/workspace-roles` now checks the service key before it parses the request body, so a request without a valid key gets 401.
