---
"auth-service": patch
---

Registry token signing accepts Ed25519 private keys in PKCS#8 v1 (the format OpenSSL writes), not only v2. Fixes `GET /v1/registry-token/jwks.json` returning 500 for such keys.
