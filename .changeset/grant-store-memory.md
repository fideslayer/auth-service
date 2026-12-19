---
"auth-service": patch
---

The in-memory workspace store (used by tests) now implements the grant rows and agent modes of `GrantRepository` like the Postgres store, including the removal of a member's agents and rows with the membership. No behavior change in the service. Part 5 of the agent and key grant enforcement (#288).
