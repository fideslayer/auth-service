---
"auth-service": minor
---

Workspaces have a nullable `registry_url`, returned by workspace reads. `PUT /v1/workspaces/{workspace_id}/registry-url` sets it and is limited to workspace owners. Only canonical `https` URLs are accepted: no userinfo, query, fragment, percent-encoding or dot segments. `null` or an empty value restores the hosted default.
