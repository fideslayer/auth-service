---
"auth-service": minor
---

Every error answer is `{"error", "code"}`, and `openapi.json` and the generated client now describe it. A request that the framework rejects (bad body) answers in the same shape. Status codes and error texts are unchanged.
