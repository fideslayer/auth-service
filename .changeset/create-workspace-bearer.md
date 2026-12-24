---
"auth-service": patch
---

`POST /v1/workspaces` accepts the signed-in user's bearer token alone, so the web app can create a workspace from the browser. The creator still comes from the verified token. A call without a valid token gets `401`, and a suspended account gets `403`. Error bodies gain an optional `hint` and a `trace_id` (the trace id, or a random code logged with the error). The client goes to 0.2.0 because its error types change.
