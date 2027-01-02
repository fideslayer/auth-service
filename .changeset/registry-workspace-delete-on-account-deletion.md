---
"auth-service": minor
---

`DELETE /v1/account` first deletes the registry data of each workspace the user solely owns, with the ordinary registry token of the user, then deletes the local rows and the Auth0 user. Workspaces with their own registry URL are not called. If the hosted registry still fails on its one attempt, the service logs an `error` line `registry_delete_failed` with the workspace id (never the token) so an operator can retry by hand, and the account deletion continues. Without a registry signing key, or with invalid registry token settings, the registry call is skipped and logged.
