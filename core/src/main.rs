use std::{env, io, path::PathBuf, sync::Arc, time::Duration};

use vernux_core::{auth::SessionManager, identity::IdentityStore};

fn state_directory() -> io::Result<PathBuf> {
    if let Some(path) = env::var_os("VERNUX_STATE_DIR") {
        return Ok(PathBuf::from(path));
    }
    if let Some(path) = env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "XDG_STATE_HOME must be an absolute path",
            ));
        }
        return Ok(path.join("vernux"));
    }
    let home = env::var_os("HOME")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
    Ok(PathBuf::from(home).join(".local/state/vernux"))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    // The development API is deliberately loopback-only. The session registry
    // is internal; no public login or token-issuance endpoint exists.
    let state_dir = state_directory()?;
    let config = vernux_core::state_store::StateStore::open(&state_dir)
        .and_then(|store| store.load_or_initialize())
        .map_err(io::Error::other)?;
    let _identities = IdentityStore::open(&state_dir).map_err(io::Error::other)?;
    let sessions =
        Arc::new(SessionManager::new(Duration::from_secs(60 * 60)).map_err(io::Error::other)?);

    let address = std::net::SocketAddr::from(([127, 0, 0, 1], 8787));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!(
        "Vernux Core development API listening on http://{address} (state revision {})",
        config.revision
    );

    axum::serve(listener, vernux_core::app(config, sessions))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
