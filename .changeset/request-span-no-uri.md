---
"auth-service": patch
---

Request spans never record the query string. A known route logs only its route template. An unknown route logs its path, without the query string.
