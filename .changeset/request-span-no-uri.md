---
"auth-service": patch
---

Request spans no longer record the full URI. Logs keep the route template, so query strings and path ids stay out of the logs.
