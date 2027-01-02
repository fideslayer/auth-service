---
"auth-service": patch
---

Workspace and inviter names in the invitation email subject and plain-text body now have control characters, including line breaks, replaced with spaces, so a name cannot start a new line or header. The HTML part is unchanged. Part of the review follow-ups for #235 (#237).
