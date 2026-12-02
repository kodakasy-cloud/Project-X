mod admin;
mod app;
mod auth;
mod config;
mod http;
mod network;
mod simulation;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::run().await
}
