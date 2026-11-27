use super::handlers::Error;
use crate::peripherals::Registry;
use axum::{Extension, Json};
use macro_core::naga::model::MouseApplyRequest;
use macro_core::peripherals::PeripheralStatus;
use std::sync::{Arc, Mutex};

pub type SharedPeripherals = Arc<Mutex<Registry>>;

pub(super) async fn run<T: Send + 'static>(
    registry: SharedPeripherals,
    work: impl FnOnce(&mut Registry) -> anyhow::Result<T> + Send + 'static,
) -> Result<Json<T>, Error> {
    tokio::task::spawn_blocking(move || {
        let mut registry = registry
            .lock()
            .map_err(|_| Error(anyhow::anyhow!("Peripheral connection lock failed")))?;
        work(&mut registry).map(Json).map_err(Error)
    })
    .await
    .map_err(|e| Error(e.into()))?
}

pub async fn status(
    Extension(registry): Extension<SharedPeripherals>,
) -> Result<Json<PeripheralStatus>, Error> {
    run(registry, |registry| Ok(registry.status())).await
}

pub async fn connect(
    Extension(registry): Extension<SharedPeripherals>,
    Json(()): Json<()>,
) -> Result<Json<PeripheralStatus>, Error> {
    run(registry, |registry| Ok(registry.connect())).await
}

pub async fn apply(
    Extension(registry): Extension<SharedPeripherals>,
    Json(request): Json<MouseApplyRequest>,
) -> Result<Json<PeripheralStatus>, Error> {
    run(registry, move |registry| {
        let result = registry.apply(request);
        if result.is_err() {
            registry.request_read();
        }
        result
    })
    .await
}
