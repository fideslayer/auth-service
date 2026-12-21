---
"auth-service": minor
---

A workspace invitation expires 7 days after it is made and has a state (`pending`, `accepted`, `revoked`; an unclaimed row past its expiry counts as expired). The create-invitation response now includes `expires_at`. A login no longer claims an expired invitation; inviting the same email again renews it.
