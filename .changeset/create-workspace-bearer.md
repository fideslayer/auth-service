---
"auth-service": patch
---

`POST /v1/workspaces` accepts the signed-in user's bearer token alone, so the web app can create a workspace from the browser. The creator still comes from the verified token. A call without a valid token gets `401`, and a suspended account gets `403`. Error bodies gain an optional `hint` and `trace_id`.
