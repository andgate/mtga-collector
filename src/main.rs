use std::{env, net::SocketAddr, path::PathBuf};

use mtga_collector::{DEFAULT_BIND_ADDRESS, api, store::Store};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let bind_address = env::var("MTGA_COLLECTOR_BIND")
        .unwrap_or_else(|_| DEFAULT_BIND_ADDRESS.to_owned())
        .parse::<SocketAddr>()?;
    let database_path = env::var_os("MTGA_COLLECTOR_DATABASE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("mtga-collector.sqlite3"));

    let _store = Store::open(&database_path)?;
    let listener = TcpListener::bind(bind_address).await?;

    info!(address = %bind_address, database = %database_path.display(), "collector started");
    axum::serve(listener, api::router())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
