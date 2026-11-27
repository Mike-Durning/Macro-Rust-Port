use crate::{Result, bindings::valid_key, catalog};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MouseBinding {
    Keyboard { modifiers: u8, key: u8 },
    Mouse { action: u8 },
    Media { usage: u16 },
    CycleDpi,
    Disabled,
    Preserved { function: [u8; 7] },
}

pub const MOUSE_ACTIONS: [(u8, &str); 7] = [
    (1, "Left click"),
    (2, "Right click"),
    (3, "Wheel press"),
    (4, "Back"),
    (5, "Forward"),
    (9, "Wheel up"),
    (10, "Wheel down"),
];

impl MouseBinding {
    pub fn from_function(function: [u8; 7]) -> Self {
        let binding = match function {
            [0, 0, 0, 0, 0, 0, 0] => Self::Disabled,
            [2, 2, modifiers, key, 0, 0, 0] if valid_key(key) || (key == 0 && modifiers != 0) => {
                Self::Keyboard { modifiers, key }
            }
            [1, 1, action, 0, 0, 0, 0] if MOUSE_ACTIONS.iter().any(|(a, _)| *a == action) => {
                Self::Mouse { action }
            }
            [6, 1, 6, 0, 0, 0, 0] => Self::CycleDpi,
            [0x0a, 2, hi, lo, 0, 0, 0]
                if catalog::MEDIA
                    .iter()
                    .any(|(u, _)| *u == u16::from_be_bytes([hi, lo])) =>
            {
                Self::Media {
                    usage: u16::from_be_bytes([hi, lo]),
                }
            }
            _ => Self::Preserved { function },
        };
        if binding.function() == function {
            binding
        } else {
            Self::Preserved { function }
        }
    }

    pub fn function(&self) -> [u8; 7] {
        match self {
            Self::Keyboard { modifiers, key } => [2, 2, *modifiers, *key, 0, 0, 0],
            Self::Mouse { action } => [1, 1, *action, 0, 0, 0, 0],
            Self::Media { usage } => [0x0a, 2, (*usage >> 8) as u8, *usage as u8, 0, 0, 0],
            Self::CycleDpi => [6, 1, 6, 0, 0, 0, 0],
            Self::Disabled => [0; 7],
            Self::Preserved { function } => *function,
        }
    }

    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Keyboard { key, modifiers }
                if !valid_key(*key) && !(*key == 0 && *modifiers != 0) =>
            {
                Err("Choose a keyboard key or at least one modifier.".into())
            }
            Self::Mouse { action } if !MOUSE_ACTIONS.iter().any(|(a, _)| a == action) => {
                Err("Unsupported mouse action.".into())
            }
            Self::Media { usage } if !catalog::MEDIA.iter().any(|(u, _)| u == usage) => {
                Err("Unsupported media key.".into())
            }
            _ => Ok(()),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::Keyboard { modifiers, key } if *key != 0 => catalog::chord_name(*modifiers, *key),
            Self::Keyboard { modifiers, .. } => catalog::MODIFIERS
                .iter()
                .filter(|(b, _)| modifiers & b != 0)
                .map(|(_, n)| *n)
                .collect::<Vec<_>>()
                .join(" + "),
            Self::Mouse { action } => MOUSE_ACTIONS
                .iter()
                .find(|(a, _)| a == action)
                .map(|(_, n)| *n)
                .unwrap_or("Mouse")
                .into(),
            Self::Media { usage } => catalog::MEDIA
                .iter()
                .find(|(u, _)| u == usage)
                .map(|(_, n)| *n)
                .unwrap_or("Media")
                .into(),
            Self::CycleDpi => "Cycle DPI".into(),
            Self::Disabled => "Disabled".into(),
            Self::Preserved { .. } => "Current device function".into(),
        }
    }
}
