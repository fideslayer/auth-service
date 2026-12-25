---
"auth-service": patch
---

The grant request schema names the `Environment` schema for `environments` instead of a second, identical enum. This is a breaking change for Rust client users: the generated `EnvironmentName` type is removed from `fideslayer-auth-service-client`, and `GrantRequest.environments` is now `Vec<Environment>`. Code that names `EnvironmentName` must use `Environment`. System ids in a grant are trimmed and then stored once, so repeated ids no longer store twice. Tests now cover archived grant writes, reset of a member's person rows only (agent and key rows stay), and reset of a member already in full access. Follow-up for #305 (#307).
