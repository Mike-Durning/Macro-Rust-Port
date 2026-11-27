use super::state::MouseModel;
use crate::state::{get, post};
use leptos::prelude::*;
use macro_core::{naga::model::MouseApplyRequest, peripherals::PeripheralStatus};

impl MouseModel {
    pub(super) fn flush(self) {
        if self.busy.get_untracked()
            || self.blocked.get_untracked()
            || self.pending.with_untracked(|p| p.is_empty())
        {
            return;
        }
        let Some(expected) = self.baseline.get_untracked() else {
            return;
        };
        let mut next = None;
        self.pending.update(|p| next = Some(p.remove(0)));
        self.busy.set(true);
        self.devices.begin_apply();
        self.error.set(false);
        self.message.set("Saving to mouse…".into());
        leptos::task::spawn_local(async move {
            let request = MouseApplyRequest {
                expected,
                change: next.unwrap(),
            };
            match post::<PeripheralStatus>("/api/devices/naga-x/apply", &request).await {
                Ok(status) => {
                    if let Some(snapshot) = status.snapshot.clone() {
                        self.baseline.set(Some(snapshot));
                    }
                    self.devices.mouse.set(status);
                    if let Err(error) = self.save_current().await {
                        self.error.set(true);
                        self.message
                            .set(format!("Saved to mouse, but profile save failed: {error}"));
                    } else if self
                        .draft
                        .with_untracked(|d| d.bindings.iter().any(|b| b.validate().is_err()))
                    {
                        self.error.set(true);
                        self.message
                            .set("Finish the incomplete keyboard assignment.".into());
                    } else {
                        self.message.set("Saved to mouse.".into());
                    }
                }
                Err(error) => {
                    self.blocked.set(true);
                    self.error.set(true);
                    self.message.set(format!(
                        "Auto-apply stopped: {error} Reconnecting; pending edits will be discarded."
                    ));
                    if let Ok(status) = get("/api/devices/naga-x").await {
                        self.devices.mouse.set(status);
                    }
                }
            }
            self.busy.set(false);
            self.devices.end_apply();
            self.flush();
        });
    }
}
