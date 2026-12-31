use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::{net::SocketAddr, time::{SystemTime, UNIX_EPOCH}};

#[derive(Serialize)]
struct Health {
    name: &'static str,
    version: &'static str,
    status: &'static str,
    unix_time: u64,
}

async fn health() -> Json<Health> {
    let unix_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();

    Json(Health {
        name: "Vernux Core",
        version: env!("CARGO_PKG_VERSION"),
        status: "ok",
        unix_time,
    })
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/health", get(health));
    let address = SocketAddr::from(([127, 0, 0, 1], 8787));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Vernux Core listening on http://{address}");
    axum::serve(listener, app).await
}
