---
"auth-service": minor
---

Custom `https://fideslayer.com/*` claims stay optional. Workspace roles now come from the database by `sub` when a token has no roles claim. A token counts as an API token when it has a `client_id` claim and a `service-account-*` `sub` or `preferred_username`, as Keycloak issues. The client id falls back to the `client_id` claim when `azp` is absent.
