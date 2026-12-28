# FidesLayer Auth Service Client

Typed Rust bindings generated from the Auth Service [`../openapi.json`](../openapi.json) contract.

## Consumer use

Add the released crate to a Registry or MCP consumer:

```toml
[dependencies]
fideslayer-auth-service-client = "0.2"
```

Configure the private API with both required credentials. `authenticated_client`
adds the caller bearer token and internal service key on every request:

```rust
use fideslayer_auth_service_client::{
    authenticated_client,
    generated::{AuthorizationRequest, ResourceAttributes, WorkspaceAction},
};

async fn authorize(user_access_token: &str) -> Result<(), Box<dyn std::error::Error>> {
    let client = authenticated_client(
        std::env::var("AUTH_SERVICE_URL")?,
        user_access_token,
        std::env::var("AUTH_SERVICE_API_KEY")?,
    );
    let resource = ResourceAttributes {
        classification: None,
        environment: None,
        resource_id: "document-1".into(),
        resource_type: "document".into(),
        system_id: None,
        workspace_id: "workspace-1".into(),
    };
    let _decision = client
        .authorize(AuthorizationRequest {
            action: WorkspaceAction::Read,
            resource,
            context: None,
        })
        .await?;
    Ok(())
}
```

The generated `HttpClient` exposes all OpenAPI operations and models under
`generated`. Callers must not use the generated `with_api_key` helper for this
service: it configures an `Authorization` header only. Use
`authenticated_client` so the mandatory `X-Auth-Service-Key` header is also
present.

## Contract generation

The generated source is committed. Install exactly the pinned generator and run:

```sh
cargo install openapi-to-rust --version 0.12.1 --locked
./scripts/generate-auth-service-client.sh
./scripts/check-auth-service-client.sh
```

`check-auth-service-client.sh` fails when `openapi.json` and the generated
client drift. CI runs this check and compiles/tests the client before release.

## Publishing

Push an `auth-service-client-v*.*.*` tag after updating the client package
version. The release workflow publishes `client/` to crates.io using the
repository `CARGO_REGISTRY_TOKEN` secret.
