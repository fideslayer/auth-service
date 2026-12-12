//! Generates the checked-in `OpenAPI` contract for Auth Service consumers.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = fideslayer_auth_service::generated_openapi_json()?;
    std::fs::write("openapi.json", format!("{document}\n"))?;
    Ok(())
}
