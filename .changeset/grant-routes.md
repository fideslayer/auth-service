---
"auth-service": minor
---

Add the owner routes that write grant rows. `GET`/`POST /v1/workspaces/{workspace_id}/grants` list and create grant rows for a member, an agent or a key, and `DELETE /v1/workspaces/{workspace_id}/grants/{grant_id}` revokes one. Only an owner may call them. A person row makes the member `custom`; an agent row needs the agent in `custom` mode (set by the next change); a key is identified by its token subject. Part 6 of the agent and key grant enforcement (#288).
