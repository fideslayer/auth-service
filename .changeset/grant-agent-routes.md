---
"auth-service": minor
---

Add the owner routes for the mode of an agent. `PUT /v1/workspaces/{workspace_id}/agents/{agent_id}` sets the person an agent acts for and its mode (`default` follows its person and drops its rows, `custom` uses its rows). `DELETE` removes the agent and its rows. `GET /v1/workspaces/{workspace_id}/grants` now lists the agent modes too. Only an owner may call them. The agent id must not be a member of the workspace. Part 8 of the agent and key grant enforcement (#288).
