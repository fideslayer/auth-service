---
"auth-service": minor
---

Adds `POST /v1/workspaces/{workspace_id}/registry-token`. A workspace member gets a short-lived RS256 JWT (10 minutes). Its `aud` is the workspace registry URL, or the hosted registry when none is set. It carries `workspace_id` and `sub`. Registries verify it with the public keys at `GET /v1/registry-token/jwks.json`. Needs the `REGISTRY_TOKEN_SIGNING_KEY`, `REGISTRY_TOKEN_ISSUER` and `HOSTED_REGISTRY_URL` settings.
