---
"auth-service": patch
---

Add `SMTP_CA_FILE`: a PEM bundle of private CA certificates that the SMTP relay connection trusts besides the public roots, for on-prem relays with an internal CA. Unset keeps the current behaviour.
