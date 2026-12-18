---
"auth-service": patch
---

Send the workspace invitation email over SMTP when `SMTP_HOST` is set and `RESEND_API_KEY` is not. Settings: `SMTP_PORT`, `SMTP_TLS`, `SMTP_USER`, `SMTP_PASSWORD`, `SMTP_FROM`. A send failure never fails the invite.
