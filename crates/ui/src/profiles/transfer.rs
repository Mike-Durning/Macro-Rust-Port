use crate::state::{Model, post};
use leptos::prelude::*;
use macro_core::model::{Profile, ProfileExport};

pub fn export(m: Model) {
    let profile = m.draft.get_untracked();
    m.task(async move {
        profile.validate()?;
        let result: Option<ProfileExport> = post("/api/profiles/export", &profile).await?;
        Ok(result
            .map(|saved| format!("Exported to {}", saved.path))
            .unwrap_or("Export cancelled.".into()))
    });
}
pub fn import(m: Model) {
    if !m.allow_discard() {
        return;
    }
    m.task(async move {
        let Some(mut profile): Option<Profile> = post("/api/profiles/import", &()).await? else {
            return Ok("Import cancelled.".into());
        };
        profile.validate()?;
        profile.id.clear();
        profile.name = m.available_profile_name(&profile.name);
        m.draft.set(profile);
        m.dirty.set(true);
        m.queue_apply();
        Ok("Imported. Syncing to board…".into())
    });
}
