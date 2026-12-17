---
"auth-service": patch
---

The workspace invitation email now comes from the `email-templates` submodule (`workspace-invite.html`, `.txt` and `.subject.txt`), rendered with minijinja. The email gains the sign-in link as plain text and an "Invited by" row.
