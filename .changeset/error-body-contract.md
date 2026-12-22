---
"auth-service": minor
---

Every error answer is `{"error", "code"}`, and `openapi.json` and the generated client now describe it. Rejected requests, unknown routes and wrong methods answer in the same shape. Status codes and error texts are unchanged.
