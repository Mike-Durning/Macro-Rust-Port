use super::Shared;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use macro_core::model::{
    AppState, ApplyRequest, ApplyResponse, IdRequest, Profile, RenameProfileRequest,
};

pub struct Error(pub(super) anyhow::Error);
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error":format!("{:#}",self.0)})),
        )
            .into_response()
    }
}
async fn run<T: Send + 'static>(
    service: Shared,
    work: impl FnOnce(&mut crate::service::Service) -> anyhow::Result<T> + Send + 'static,
) -> Result<Json<T>, Error> {
    tokio::task::spawn_blocking(move || {
        let mut service = service
            .lock()
            .map_err(|_| anyhow::anyhow!("Device service lock failed"))?;
        work(&mut service)
    })
    .await
    .map_err(|e| Error(e.into()))?
    .map(Json)
    .map_err(Error)
}
pub async fn state(State(s): State<Shared>) -> Result<Json<AppState>, Error> {
    run(s, |s| s.state()).await
}
pub async fn applied_profile(State(s): State<Shared>) -> Result<Json<Option<Profile>>, Error> {
    run(s, |s| Ok(s.applied_profile())).await
}
pub async fn refresh(State(s): State<Shared>) -> Result<Json<AppState>, Error> {
    run(s, |s| s.refresh()).await
}
pub async fn profile(
    State(s): State<Shared>,
    Path(id): Path<String>,
) -> Result<Json<Profile>, Error> {
    run(s, move |s| s.store.load(&id)).await
}
pub async fn save(State(s): State<Shared>, Json(p): Json<Profile>) -> Result<Json<Profile>, Error> {
    run(s, move |s| s.store.save(p)).await
}
pub async fn rename(
    State(s): State<Shared>,
    Json(p): Json<RenameProfileRequest>,
) -> Result<Json<Profile>, Error> {
    run(s, move |s| s.rename_profile(p)).await
}
pub async fn delete(
    State(s): State<Shared>,
    Json(p): Json<IdRequest>,
) -> Result<Json<AppState>, Error> {
    run(s, move |s| {
        s.delete(&p.id)?;
        s.state()
    })
    .await
}
pub async fn apply(
    State(s): State<Shared>,
    Json(p): Json<ApplyRequest>,
) -> Result<Json<ApplyResponse>, Error> {
    run(s, move |s| {
        let result = s.apply(p);
        if result.is_err() {
            s.request_read();
        }
        result
    })
    .await
}
pub async fn cancel(State(s): State<Shared>) -> Result<Json<AppState>, Error> {
    run(s, |s| {
        s.cancel();
        s.state()
    })
    .await
}
