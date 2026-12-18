---
"auth-service": patch
---

Bump jsonwebtoken from 9 to 10 with the `aws_lc_rs` crypto provider (not `rust_crypto`, which pulls `rsa`, RUSTSEC-2023-0071). Token signing and verification keep the same behavior.
