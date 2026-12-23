---
"auth-service": minor
---

The error answers that `openapi.json` documents are `{"error", "code", "trace_id"}`, and the generated client describes them. A request body that the framework rejects answers in the same shape. `trace_id` finds the log line of the error. Status codes and existing error texts are unchanged. Request logs and spans record the route template, not the request URI.
