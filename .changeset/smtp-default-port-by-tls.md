---
"auth-service": patch
---

Default `SMTP_PORT` to the port that matches `SMTP_TLS`: 587 for `starttls`, 465 for `tls`, 25 for `none`. An explicit `SMTP_PORT` still wins.
