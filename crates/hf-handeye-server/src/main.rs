//! Handeye Server Binary

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = hf_handeye_core::build_handeye_server()?;
    hf_server_common::run_http(server, "hf-handeye", "1.0.0").await
}
