use super::{draft::Draft, profile_actions::ROOT, state::MouseModel};
use crate::state::{get, post};
use leptos::prelude::*;
use macro_core::{
    naga::profiles::{MouseProfile, MouseProfileApplyRequest},
    peripherals::PeripheralStatus,
};

impl MouseModel {
    pub fn profile_task(
        self,
        future: impl std::future::Future<Output = Result<(), String>> + 'static,
    ) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.devices.begin_apply();
        leptos::task::spawn_local(async move {
            match future.await {
                Ok(()) => {
                    self.error.set(false);
                    self.message.set("Ready".into());
                }
                Err(error) => {
                    self.error.set(true);
                    self.message.set(error);
                }
            }
            self.busy.set(false);
            self.devices.end_apply();
            self.flush();
        });
    }

    pub fn select_profile(self, profile: MouseProfile) {
        if !self.ready() {
            return;
        }
        self.profile_task(async move {
            let expected = self
                .baseline
                .get_untracked()
                .ok_or("Mouse is disconnected")?;
            let request = MouseProfileApplyRequest {
                expected,
                profile: profile.clone(),
            };
            match post::<PeripheralStatus>(&format!("{ROOT}/apply"), &request).await {
                Ok(status) => {
                    let snapshot = status
                        .snapshot
                        .as_ref()
                        .ok_or("Mouse settings are unavailable")?;
                    let mut draft = Draft::from_snapshot(snapshot, status.last_lighting_color);
                    self.pending.with_untracked(|pending| {
                        for change in pending {
                            draft.change(change);
                        }
                    });
                    self.draft.set(draft);
                    self.baseline.set(status.snapshot.clone());
                    self.devices.mouse.set(status);
                    self.remember_profile(profile);
                    Ok(())
                }
                Err(error) => {
                    self.pending.set(Vec::new());
                    if let Ok(status) = get::<PeripheralStatus>("/api/devices/naga-x").await {
                        self.blocked.set(status.snapshot.is_none());
                        self.devices.mouse.set(status);
                    }
                    Err(format!(
                        "{error} Reconnecting; pending edits will be discarded."
                    ))
                }
            }
        });
    }
}
