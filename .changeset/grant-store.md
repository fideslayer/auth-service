---
"auth-service": patch
---

Add the store of grant rows and agent modes to `GrantRepository`: list, add and delete grant rows, and list, set and delete agent modes, with the Postgres implementation. Nothing calls them yet, so no behavior changes. The in-memory store answers with an error until the next change. Part 4 of the agent and key grant enforcement (#288).
