---
"auth-service": minor
---

Add the owner routes that write the agent and key rules. `GET`/`POST /v1/workspaces/{workspace_id}/grants` list and create grant rows for a member, an agent or a key, `DELETE /v1/workspaces/{workspace_id}/grants/{grant_id}` revokes one, and `PUT`/`DELETE /v1/workspaces/{workspace_id}/agents/{agent_id}` set or remove the mode of an agent (`default` follows its person, `custom` uses its rows). Only an owner may call them. A person row makes the member `custom`; an agent row needs the agent in `custom` mode; a key is identified by its token subject. Part 6 of the agent and key grant enforcement (#288).
