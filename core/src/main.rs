use std::net::SocketAddr;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // The development API is deliberately loopback-only. Do not expose it on
    // a network interface until authentication and authorization are shipped.
    let address = SocketAddr::from(([127, 0, 0, 1], 8787));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Vernux Core development API listening on http://{address}");

    axum::serve(listener, vernux_core::app())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
