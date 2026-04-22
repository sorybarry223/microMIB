//! `micromib` binary: Axum on `HOST`:`PORT`, optional `STATIC_DIR` (Vite `dist/` for SPA).

use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;
use axum::Router;
use tokio::net::TcpListener;
use tower_http::services::{ServeDir, ServeFile};

use micromib::app_router;

fn static_dir() -> Option<PathBuf> {
    std::env::var("STATIC_DIR")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.exists() && p.is_dir())
}

fn make_app() -> Router {
    if let Some(dir) = static_dir() {
        let index = dir.join("index.html");
        app_router()
            .fallback_service(ServeDir::new(&dir).not_found_service(ServeFile::new(index)))
    } else {
        app_router()
    }
}

#[tokio::main]
async fn main() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| u16::from_str(&s).ok())
        .unwrap_or(8080);
    let addr: SocketAddr = format!("{host}:{port}").parse().expect("valid HOST/PORT");
    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to listen");
    let app = make_app();
    let actual = listener.local_addr().expect("local address");
    tracing::info!(%actual, "micromib: API /api/*; STATIC_DIR = {:?}", static_dir());
    axum::serve(listener, app).await.expect("server");
}
