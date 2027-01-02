---
"auth-service": patch
---

The invitation migration is now safe while the previous version still runs (rollout or rollback). Invitation rows move to `workspace_invitation_records`, and `workspace_invitations` becomes a view that the previous version still uses. A rule limits its claim to usable invitations, so it never claims a revoked or expired invite. A trigger makes its re-invite renew the invite as the current version does.
