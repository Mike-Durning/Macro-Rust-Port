mod revisions;
pub(crate) mod watcher;

use axum::{Extension, Router, http::StatusCode, response::Html, routing::get};
use std::{path::PathBuf, sync::Arc};

pub fn active() -> bool {
    std::env::var_os("LEPTOS_WATCH").is_some()
}

pub fn site_root(fallback: PathBuf) -> PathBuf {
    if active() {
        std::env::var_os("LEPTOS_SITE_ROOT")
            .map(PathBuf::from)
            .unwrap_or(fallback)
    } else {
        fallback
    }
}

pub fn policy(production: &'static str) -> &'static str {
    if active() {
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self' ws://127.0.0.1:3402; img-src 'self' data:; object-src 'none'; frame-ancestors 'none'; base-uri 'none'"
    } else {
        production
    }
}

pub fn install<S: Clone + Send + Sync + 'static>(router: Router<S>, site: PathBuf) -> Router<S> {
    if !active() {
        return router;
    }
    router
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/__dev/status", get(revisions::status))
        .layer(Extension(Arc::new(site)))
}

async fn index(Extension(site): Extension<Arc<PathBuf>>) -> Result<Html<String>, StatusCode> {
    let html = tokio::fs::read_to_string(site.join("shell.html"))
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Html(html.replacen(
        "<script type=\"module\" src=\"/bootstrap.js\"></script>",
        "<script src=\"/development.js\"></script><script type=\"module\" src=\"/bootstrap.js\"></script>", 1)))
}
