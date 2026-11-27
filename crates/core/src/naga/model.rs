use super::{bindings::MouseBinding, controls::CONTROL_IDS};
use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseSnapshot {
    pub firmware: [u8; 2],
    pub serial: String,
    pub polling_rate: u16,
    pub dpi_x: u16,
    pub dpi_y: u16,
    /// Raw lighting selector 0x01 level; both selectors are required for linked edits.
    pub brightness: u8,
    /// Raw lighting selector 0x11 level, validated separately during preflight/readback.
    pub side_brightness: u8,
    pub functions: [[u8; 7]; 18],
}

pub fn brightness_percent(value: u8) -> u8 {
    ((value as u32 * 100 + 127) / 255) as u8
}
pub fn brightness_value(percent: u8) -> u8 {
    ((percent as u32 * 255) / 100) as u8
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MouseChange {
    Binding {
        control: usize,
        binding: MouseBinding,
    },
    PollingRate {
        hz: u16,
    },
    Dpi {
        dpi: u16,
    },
    Brightness {
        percent: u8,
    },
    Lighting {
        color: Option<[u8; 3]>,
        level: u8,
    },
    Defaults,
}

impl MouseChange {
    pub fn key(&self) -> usize {
        match self {
            Self::Binding { control, .. } => *control,
            Self::PollingRate { .. } => 18,
            Self::Dpi { .. } => 19,
            Self::Brightness { .. } | Self::Lighting { .. } => 20,
            Self::Defaults => 21,
        }
    }

    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Binding { control, .. } if *control >= CONTROL_IDS.len() => {
                Err("Unknown Naga X control.".into())
            }
            Self::Binding { binding, .. } => binding.validate(),
            Self::PollingRate { hz } if ![125, 500, 1000].contains(hz) => {
                Err("Polling rate must be 125, 500 or 1000 Hz.".into())
            }
            Self::Dpi { dpi } if !(100..=18000).contains(dpi) => {
                Err("DPI must be between 100 and 18000.".into())
            }
            Self::Brightness { percent } if *percent > 100 => {
                Err("Brightness must be between 0 and 100%.".into())
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseApplyRequest {
    pub expected: MouseSnapshot,
    pub change: MouseChange,
}
