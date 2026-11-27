use super::*;
use macro_core::profile_names::{available_name, validate_name, validate_unique_name};

impl Model {
    pub fn delete_profile(self, id: String) {
        let name = self.server.with_untracked(|s| {
            s.profiles
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_default()
        });
        self.task(async move {
            let state: AppState =
                post("/api/profiles/delete", &IdRequest { id: id.clone() }).await?;
            self.server.set(state);
            if self.draft.with_untracked(|p| p.id == id) {
                self.draft.update(|p| p.id.clear());
                self.dirty.set(true);
                // Keep the draft without recreating the deleted preset on reconnect.
                // A fresh recovery read clears any previous apply failure's block.
                self.queue.update(|q| {
                    q.revision += 1;
                    q.pending = false;
                });
            }
            Ok(format!("Profile \"{name}\" deleted."))
        });
    }
    pub fn rename_profile_error(self, id: &str, name: &str) -> Option<String> {
        validate_name(name)
            .and_then(|_| {
                self.server
                    .with(|s| validate_unique_name(id, name, &s.profiles))
            })
            .err()
    }
    pub async fn rename_profile(self, request: RenameProfileRequest) -> Result<(), String> {
        let saved: Profile = post("/api/profiles/rename", &request).await?;
        self.server.set(get("/api/state").await?);
        self.draft.update(|p| {
            if p.id == saved.id {
                p.name = saved.name;
            }
        });
        Ok(())
    }
    pub fn profile_name_error(self) -> Option<String> {
        self.draft.with(|p| {
            self.server
                .with(|s| validate_unique_name(&p.id, &p.name, &s.profiles).err())
        })
    }
    pub(super) fn validate_draft(self) -> Result<(), String> {
        let profile = self.draft.get_untracked();
        profile.validate()?;
        self.server
            .with_untracked(|s| validate_unique_name(&profile.id, &profile.name, &s.profiles))
    }
    pub fn available_profile_name(self, name: &str) -> String {
        self.server
            .with_untracked(|s| available_name(name, &s.profiles))
    }
    pub fn save(self) {
        if let Err(error) = self.validate_draft() {
            self.error.set(true);
            self.message.set(error);
            return;
        }
        let profile = self.draft.get_untracked();
        self.task(async move {
            let saved: Profile = post("/api/profiles/save", &profile).await?;
            self.draft.set(saved);
            self.dirty.set(false);
            self.server.set(get("/api/state").await?);
            Ok("Profile saved on this PC.".into())
        });
    }
    pub fn select_profile(self, id: String) {
        if !self.allow_discard() {
            return;
        }
        self.task(async move {
            self.draft.set(get(&format!("/api/profiles/{id}")).await?);
            self.dirty.set(false);
            self.queue_apply();
            Ok("Selected profile is syncing to the board…".into())
        });
    }
    pub fn new_profile(self) {
        let name = self.available_profile_name("New profile");
        self.edit(|p| {
            p.id.clear();
            p.name = name;
        });
        self.dirty.set(true);
        if !self.queue.get_untracked().blocked {
            self.message
                .set("New profile copied. Changes apply automatically.".into());
            self.error.set(false);
        }
    }
    pub fn allow_discard(self) -> bool {
        (!self.dirty.get_untracked() && !self.queue.get_untracked().pending)
            || web_sys::window()
                .unwrap()
                .confirm_with_message("Discard unsaved profile edits?")
                .unwrap_or(false)
    }
}
