---
"auth-service": patch
---

Align the tracing lock entry in `Cargo.lock` with `client/Cargo.lock` (tracing 0.1.45). Also bumps tracing-attributes to 0.1.32 and syn to 3.0.10 in the root lock, and aligns `client/Cargo.lock` on syn 3.0.10 so the two locks agree; these change the proc-macro build inputs. Gives the hosted registry delete retry failure its own `ServiceError::HostedRegistryDelete` variant instead of a bare `String`.
