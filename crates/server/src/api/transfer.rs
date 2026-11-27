use super::handlers::Error;
use axum::Json;
use macro_core::model::{Profile, ProfileExport};

// A user may leave a picker open; never hold the device service lock while waiting.
async fn file_task<T: Send + 'static>(
    work: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> Result<Json<T>, Error> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| Error(e.into()))?
        .map(Json)
        .map_err(Error)
}

pub async fn export(Json(profile): Json<Profile>) -> Result<Json<Option<ProfileExport>>, Error> {
    file_task(move || crate::profile_transfer::export(profile)).await
}

pub async fn import() -> Result<Json<Option<Profile>>, Error> {
    file_task(crate::profile_transfer::import).await
}
