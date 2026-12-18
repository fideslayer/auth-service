---
"auth-service": patch
---

`DELETE /v1/account` now deletes the user's data held by this service in every `IDP_USER_DELETION` mode, then the Auth0 user. It deletes the user's memberships, default workspace link and sent invitations. It also deletes each workspace where the user is the only owner, with its other members, invitations and grants. The registry has no workspace deletion API yet, so its data for those workspaces stays; the deleted workspace ids are logged. The user's id stays in `created_by` of workspaces and grants that other owners keep.
