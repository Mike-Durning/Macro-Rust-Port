use super::{Registry, naga_x::Session, transaction};
use anyhow::{Context, ensure};
use macro_core::{
    naga::{
        lighting::DEFAULT_COLOR,
        model::{MouseApplyRequest, MouseChange},
    },
    peripherals::PeripheralStatus,
};

impl Registry {
    pub(super) fn read_settings(&mut self) {
        self.read_requested = false;
        match self.session.as_ref().map(Session::snapshot).transpose() {
            Ok(snapshot) => {
                if snapshot.is_some() {
                    self.status.read_generation += 1;
                }
                self.status.snapshot = snapshot;
                self.write_blocked = false;
                self.status.error = None;
            }
            Err(error) => {
                self.session = None;
                self.status.snapshot = None;
                self.status.last_lighting_color = None;
                self.write_blocked = true;
                self.status.error = Some(format!("{error:#}"));
            }
        }
    }

    pub fn apply(&mut self, request: MouseApplyRequest) -> anyhow::Result<PeripheralStatus> {
        request.change.validate().map_err(anyhow::Error::msg)?;
        ensure!(
            !self.write_blocked,
            "Mouse is reconnecting; wait for settings to be read before editing again"
        );
        let color = match &request.change {
            MouseChange::Lighting { color, .. } => *color,
            MouseChange::Defaults => Some(DEFAULT_COLOR),
            _ => None,
        };
        let result = transaction::apply(
            self.session.as_mut().context("Connect the Naga X first")?,
            request,
        );
        match result {
            Ok(snapshot) => {
                self.status.snapshot = Some(snapshot);
                if color.is_some() {
                    self.status.last_lighting_color = color;
                }
                self.status.error = None;
            }
            Err(error) => {
                self.write_blocked = true;
                self.status.snapshot = None;
                self.status.last_lighting_color = None;
                self.status.error = Some(format!("{error:#}"));
                return Err(error);
            }
        }
        Ok(self.status.clone())
    }
}
