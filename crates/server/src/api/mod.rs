mod guard;
mod handlers;
mod mouse_profiles;
pub(crate) mod peripherals;
mod shutdown;
mod transfer;
use crate::service::Service;
use axum::{
    Extension, Router,
    http::{HeaderValue, header},
    middleware,
    routing::{get, post},
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};
pub type Shared = Arc<Mutex<Service>>;

pub fn router(
    service: Shared,
    site: PathBuf,
    data: PathBuf,
    shutdown: crate::shutdown::Shutdown,
) -> anyhow::Result<Router> {
    let peripherals = Arc::new(Mutex::new(crate::peripherals::Registry::new(data)?));
    crate::connections::start(service.clone(), peripherals.clone());
    let router = Router::new()
        .route("/api/state", get(handlers::state))
        .route("/api/devices/naga-x", get(peripherals::status))
        .route("/api/devices/naga-x/connect", post(peripherals::connect))
        .route("/api/devices/naga-x/apply", post(peripherals::apply))
        .route("/api/devices/naga-x/profiles", get(mouse_profiles::list))
        .route(
            "/api/devices/naga-x/profiles/save",
            post(mouse_profiles::save),
        )
        .route(
            "/api/devices/naga-x/profiles/rename",
            post(mouse_profiles::rename),
        )
        .route(
            "/api/devices/naga-x/profiles/delete",
            post(mouse_profiles::delete),
        )
        .route(
            "/api/devices/naga-x/profiles/apply",
            post(mouse_profiles::apply),
        )
        .route("/api/applied-profile", get(handlers::applied_profile))
        .route("/api/refresh", post(handlers::refresh))
        .route("/api/apply", post(handlers::apply))
        .route("/api/profiles/{id}", get(handlers::profile))
        .route("/api/profiles/save", post(handlers::save))
        .route("/api/profiles/rename", post(handlers::rename))
        .route("/api/profiles/delete", post(handlers::delete))
        .route("/api/profiles/export", post(transfer::export))
        .route("/api/profiles/import", post(transfer::import))
        .route("/api/cancel", post(handlers::cancel))
        .route("/api/shutdown", post(shutdown::request))
        .fallback_service(ServeDir::new(site.clone()));
    #[cfg(feature = "development")]
    let router = crate::development::install(router, site);
    let policy = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; object-src 'none'; frame-ancestors 'none'; base-uri 'none'";
    #[cfg(feature = "development")]
    let policy = crate::development::policy(policy);
    Ok(router
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(policy),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(middleware::from_fn(guard::local_request))
        .layer(axum::extract::DefaultBodyLimit::max(1024 * 1024))
        .layer(Extension(peripherals))
        .layer(Extension(shutdown))
        .with_state(service))
}
