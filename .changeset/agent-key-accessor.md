---
"auth-service": minor
---

`POST /v1/authorize` and `POST /v1/service/workspace-actions/check` now decide agents and keys by their rows. The caller is found by its token subject: a person (a membership), else an agent (an `agent_permission_modes` row), else a key (`workspace_grants` rows with principal kind `key`), else deny. An agent never exceeds its person: its person decides first, then its own mode and rows narrow the result, and a custom agent with no rows has no access. A key acts only through its rows. Members decide as before, and nothing is denied that was allowed, because no agent or key row existed before. Part 2 of the agent and key grant enforcement (#288).
