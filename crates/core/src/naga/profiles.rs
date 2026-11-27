use super::{
    bindings::MouseBinding,
    model::{MouseChange, MouseSnapshot},
};
use crate::{Result, profile_names};
use serde::{Deserialize, Serialize};

/// A local Naga X preset. Identity comes from the connected mouse, never this file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseProfile {
    pub format_version: u8,
    pub id: String,
    pub name: String,
    pub bindings: [MouseBinding; 18],
    pub polling_rate: u16,
    pub dpi_x: u16,
    pub dpi_y: u16,
    pub brightness: u8,
    pub side_brightness: u8,
    /// Saved intent, not a claim that the device's effect can be read.
    pub color: Option<[u8; 3]>,
}

impl MouseProfile {
    pub fn from_snapshot(snapshot: &MouseSnapshot, color: Option<[u8; 3]>) -> Self {
        Self {
            format_version: 1,
            id: String::new(),
            name: "Current mouse".into(),
            bindings: snapshot.functions.map(MouseBinding::from_function),
            polling_rate: snapshot.polling_rate,
            dpi_x: snapshot.dpi_x,
            dpi_y: snapshot.dpi_y,
            brightness: snapshot.brightness,
            side_brightness: snapshot.side_brightness,
            color,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.format_version != 1 {
            return Err("Unsupported mouse profile format.".into());
        }
        profile_names::validate_name(&self.name)?;
        MouseChange::PollingRate {
            hz: self.polling_rate,
        }
        .validate()?;
        MouseChange::Dpi { dpi: self.dpi_x }.validate()?;
        MouseChange::Dpi { dpi: self.dpi_y }.validate()?;
        for binding in &self.bindings {
            binding.validate()?;
        }
        Ok(())
    }

    pub fn target(&self, before: &MouseSnapshot) -> Result<MouseSnapshot> {
        self.validate()?;
        let mut target = before.clone();
        for (index, binding) in self.bindings.iter().enumerate() {
            if let MouseBinding::Preserved { function } = binding
                && *function != before.functions[index]
            {
                return Err("Unknown mouse functions can only be preserved in place.".into());
            }
            target.functions[index] = binding.function();
        }
        target.polling_rate = self.polling_rate;
        target.dpi_x = self.dpi_x;
        target.dpi_y = self.dpi_y;
        target.brightness = self.brightness;
        target.side_brightness = self.side_brightness;
        Ok(target)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseProfileApplyRequest {
    pub expected: MouseSnapshot,
    pub profile: MouseProfile,
}
