use super::{Registry, profile_transaction};
use anyhow::{Context, ensure};
use macro_core::{naga::profiles::MouseProfileApplyRequest, peripherals::PeripheralStatus};

impl Registry {
    pub fn apply_profile(
        &mut self,
        request: MouseProfileApplyRequest,
    ) -> anyhow::Result<PeripheralStatus> {
        self.profiles.validate_save(&request.profile)?;
        ensure!(
            !self.write_blocked,
            "Mouse is reconnecting; wait before editing again"
        );
        let color = request.profile.color;
        let result = profile_transaction::apply(
            self.session.as_mut().context("Mouse is disconnected")?,
            request,
            self.status.last_lighting_color,
        );
        match result {
            Ok(snapshot) => {
                self.status.snapshot = Some(snapshot);
                if color.is_some() {
                    self.status.last_lighting_color = color;
                }
                self.status.error = None;
                Ok(self.status.clone())
            }
            Err(error) => {
                self.write_blocked = true;
                self.status.snapshot = None;
                self.status.last_lighting_color = None;
                self.status.error = Some(format!("{error:#}"));
                Err(error)
            }
        }
    }
}
