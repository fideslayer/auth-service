---
"auth-service": minor
---

`DELETE /v1/account` first deletes the registry data of each workspace the user solely owns, with the ordinary registry token of the user, then deletes the local rows and the Auth0 user. Workspaces with their own registry URL are not called. If the hosted registry fails after 3 attempts, nothing is deleted and the call returns 502, so the user can retry. Without a registry signing key the registry call is skipped.
