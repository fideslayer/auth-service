---
"auth-service": patch
---

`POST /v1/workspaces` names each 403 cause (`account suspended`, `service key required`) with a hint, returns the JSON error body for a malformed body, and documents `ErrorResponse` in the API contract.
