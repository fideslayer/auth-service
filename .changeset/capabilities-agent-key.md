---
"auth-service": minor
---

`POST /v1/verify` and the MCP capability list now count agents and keys through their rows. A subject with no membership that is an agent (a mode row) or a key (rows) gets the workspaces its rows name, and no workspace of its own; its capabilities follow its rows (an agent never exceeds its person). A subject with no row is treated as before. Part 7 of the agent and key grant enforcement (#288).
