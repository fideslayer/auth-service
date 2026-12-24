---
"auth-service": patch
---

The invitation migration is now safe while the previous version still runs (rollout or rollback). Invitation rows move to `workspace_invitation_records`, and `workspace_invitations` becomes a view of usable invitations only, so the previous version never claims a revoked or expired invite. A re-invite from the previous version renews the invite as the current version does.
