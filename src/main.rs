//! Auth Service executable entrypoint.

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    fideslayer_auth_service::run().await
}
