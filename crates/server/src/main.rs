mod api;
mod connections;
#[cfg(feature = "development")]
mod development;
mod device;
mod peripherals;
mod profile_transfer;
mod runtime;
mod service;
mod shutdown;
mod storage;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_target(false).init();
    let root = std::env::var_os("MACROPAD_ROOT")
        .map(PathBuf::from)
        .unwrap_or(std::env::current_exe()?.parent().unwrap().to_path_buf());
    if std::env::args().any(|a| a == "--inspect") {
        let mut board = device::LiveBoard::open()?;
        use device::Board;
        println!("{}", serde_json::to_string_pretty(&board.snapshot()?)?);
        return Ok(());
    }
    if std::env::args().any(|a| a == "--naga-inspect") {
        println!(
            "{}",
            serde_json::to_string_pretty(&peripherals::inspect()?)?
        );
        return Ok(());
    }
    let service = service::Service::new(root.join("data"))?;
    let shared = Arc::new(Mutex::new(service));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3401").await?;
    tracing::info!("Macro Rust Port: http://127.0.0.1:3401 (local USB service)");
    let site = root.join("site");
    #[cfg(feature = "development")]
    let site = development::site_root(site);
    let shutdown = shutdown::Shutdown::new();
    let router = api::router(shared.clone(), site, root.join("data"), shutdown.clone())?;
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown.requested())
        .await?;
    tokio::task::spawn_blocking(move || {
        if let Ok(service) = shared.lock() {
            service.cancel();
        }
    })
    .await?;
    Ok(())
}
