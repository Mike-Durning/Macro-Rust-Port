use super::{
    handlers::Error,
    peripherals::{SharedPeripherals, run},
};
use axum::{Extension, Json};
use macro_core::{
    model::{IdRequest, RenameProfileRequest},
    naga::profiles::{MouseProfile, MouseProfileApplyRequest},
    peripherals::PeripheralStatus,
};

pub async fn list(
    Extension(r): Extension<SharedPeripherals>,
) -> Result<Json<Vec<MouseProfile>>, Error> {
    run(r, |r| r.profiles.list()).await
}

pub async fn save(
    Extension(r): Extension<SharedPeripherals>,
    Json(p): Json<MouseProfile>,
) -> Result<Json<MouseProfile>, Error> {
    run(r, |r| r.profiles.save(p)).await
}

pub async fn rename(
    Extension(r): Extension<SharedPeripherals>,
    Json(p): Json<RenameProfileRequest>,
) -> Result<Json<MouseProfile>, Error> {
    run(r, move |r| r.profiles.rename(&p.id, p.name)).await
}

pub async fn delete(
    Extension(r): Extension<SharedPeripherals>,
    Json(p): Json<IdRequest>,
) -> Result<Json<Vec<MouseProfile>>, Error> {
    run(r, move |r| r.profiles.delete(&p.id)).await
}

pub async fn apply(
    Extension(r): Extension<SharedPeripherals>,
    Json(p): Json<MouseProfileApplyRequest>,
) -> Result<Json<PeripheralStatus>, Error> {
    run(r, |r| {
        let result = r.apply_profile(p);
        if result.is_err() {
            r.request_read();
        }
        result
    })
    .await
}
