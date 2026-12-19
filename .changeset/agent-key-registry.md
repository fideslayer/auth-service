---
"auth-service": minor
---

`POST /v1/workspaces/{workspace_id}/registry-token` now counts agents and keys through their rows. The registry token goes to a member as before, and to an agent in default mode or an agent or key with at least one view row. It stays an identity token: the registry decides each call through `/v1/authorize`, which narrows agents and keys by their rows. The MCP capability list follows in a separate change. Part 3 of the agent and key grant enforcement (#288).
