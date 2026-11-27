use super::state::MouseModel;
use crate::state::{get, post};
use leptos::prelude::*;
use macro_core::{
    model::{IdRequest, ProfileSummary, RenameProfileRequest},
    naga::profiles::MouseProfile,
    profile_names,
};

pub(super) const ROOT: &str = "/api/devices/naga-x/profiles";
const SELECTED: &str = "macro-rust.naga-profile";

impl MouseModel {
    pub fn name_error(self, id: &str, name: &str) -> Option<String> {
        let profiles: Vec<_> = self.profiles.with(|p| {
            p.iter()
                .map(|p| ProfileSummary {
                    id: p.id.clone(),
                    name: p.name.clone(),
                })
                .collect()
        });
        profile_names::validate_name(name)
            .and_then(|_| profile_names::validate_unique_name(id, name, &profiles))
            .err()
    }

    pub fn profile_name_error(self) -> Option<String> {
        self.name_error(&self.profile_id.get(), &self.profile_name.get())
    }

    fn available_mouse_name(self, name: &str) -> String {
        let profiles: Vec<_> = self.profiles.with_untracked(|p| {
            p.iter()
                .map(|p| ProfileSummary {
                    id: p.id.clone(),
                    name: p.name.clone(),
                })
                .collect()
        });
        profile_names::available_name(name, &profiles)
    }

    pub(super) fn load_profiles(self) {
        leptos::task::spawn_local(async move {
            match get(ROOT).await {
                Ok(profiles) => {
                    self.profiles.set(profiles);
                    self.profiles_loaded.set(true);
                    self.restore_profile_identity();
                }
                Err(error) => {
                    self.error.set(true);
                    self.message.set(error);
                }
            }
        });
    }

    pub(super) fn restore_profile_identity(self) {
        let Some(snapshot) = self.baseline.get_untracked() else {
            return;
        };
        let stored = storage().and_then(|s| s.get_item(SELECTED).ok().flatten());
        let selected = self.profiles.with_untracked(|profiles| {
            profiles
                .iter()
                .find(|p| {
                    Some(&p.id) == stored.as_ref() && p.target(&snapshot).as_ref() == Ok(&snapshot)
                })
                .cloned()
        });
        if let Some(profile) = selected {
            self.profile_id.set(profile.id);
            self.profile_name.set(profile.name);
        } else {
            self.profile_id.set(String::new());
            self.profile_name
                .set(self.available_mouse_name("Current mouse"));
        }
    }

    pub(super) fn remember_profile(self, profile: MouseProfile) {
        if let Some(storage) = storage() {
            let _ = storage.set_item(SELECTED, &profile.id);
        }
        self.profile_id.set(profile.id.clone());
        self.profile_name.set(profile.name.clone());
        self.profiles.update(|profiles| {
            profiles.retain(|p| p.id != profile.id);
            profiles.push(profile);
            profiles.sort_by_key(|p| p.name.to_lowercase());
        });
    }

    pub(super) async fn save_current(self) -> Result<(), String> {
        let snapshot = self
            .baseline
            .get_untracked()
            .ok_or("Mouse is disconnected")?;
        let color = self
            .devices
            .mouse
            .with_untracked(|s| s.last_lighting_color)
            .or_else(|| {
                self.profiles.with_untracked(|profiles| {
                    profiles
                        .iter()
                        .find(|p| p.id == self.profile_id.get_untracked())
                        .and_then(|p| p.color)
                })
            });
        let mut profile = MouseProfile::from_snapshot(&snapshot, color);
        profile.id = self.profile_id.get_untracked();
        profile.name = self.profile_name.get_untracked();
        let profile = post(&format!("{ROOT}/save"), &profile).await?;
        self.remember_profile(profile);
        Ok(())
    }

    pub fn new_profile(self) {
        self.profile_task(async move {
            self.profile_id.set(String::new());
            self.profile_name
                .set(self.available_mouse_name("New profile"));
            self.save_current().await
        });
    }

    pub fn rename_profile(self, id: String, name: String) {
        self.profile_task(async move {
            if let Some(error) = self.name_error(&id, &name) {
                return Err(error);
            }
            let profile: MouseProfile = post(
                &format!("{ROOT}/rename"),
                &RenameProfileRequest { id, name },
            )
            .await?;
            if self.profile_id.get_untracked() == profile.id {
                self.profile_name.set(profile.name.clone());
            }
            self.profiles.update(|profiles| {
                if let Some(old) = profiles.iter_mut().find(|p| p.id == profile.id) {
                    *old = profile;
                }
                profiles.sort_by_key(|p| p.name.to_lowercase());
            });
            Ok(())
        });
    }

    pub fn save_profile_name(self) {
        if self.profile_id.with_untracked(|id| id.is_empty()) {
            self.profile_task(async move { self.save_current().await });
        } else {
            self.rename_profile(
                self.profile_id.get_untracked(),
                self.profile_name.get_untracked(),
            );
        }
    }

    pub fn delete_profile(self, id: String) {
        self.profile_task(async move {
            self.profiles
                .set(post(&format!("{ROOT}/delete"), &IdRequest { id: id.clone() }).await?);
            if self.profile_id.get_untracked() == id {
                self.profile_id.set(String::new());
                self.profile_name
                    .set(self.available_mouse_name("Current mouse"));
                if let Some(storage) = storage() {
                    let _ = storage.remove_item(SELECTED);
                }
            }
            Ok(())
        });
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
