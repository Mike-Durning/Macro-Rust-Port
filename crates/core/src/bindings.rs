use crate::{Result, catalog};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Binding {
    Unassigned,
    Hotkey { modifiers: u8, key: u8 },
    Media { usage: u16 },
    Macro { steps: Vec<MacroStep> },
    Raw { bytes: [u8; 4] },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MacroStep {
    Hotkey { modifiers: u8, key: u8 },
    Text { text: String },
    Delay { ms: u32 },
    Media { usage: u16 },
}

pub fn trigger(slot: usize) -> (u8, u8) {
    // 25 unique, non-Windows global hotkeys; F13-F24 and three modifier groups.
    let modifiers = [5, 7, 6][slot / 12]; // Ctrl+Alt, Ctrl+Alt+Shift, Alt+Shift
    (modifiers, 104 + (slot % 12) as u8)
}

pub fn common_modifiers(modifiers: u8) -> u8 {
    (modifiers & 15) | (modifiers >> 4)
}

impl Binding {
    pub fn from_entry(bytes: [u8; 4]) -> Self {
        match bytes {
            [0x13, 0, 0, 0] => Self::Unassigned,
            [0x20, modifiers, key, 0] if valid_key(key) => Self::Hotkey { modifiers, key },
            [0x30, lo, hi, 0]
                if catalog::MEDIA
                    .iter()
                    .any(|(id, _)| *id == u16::from_le_bytes([lo, hi])) =>
            {
                Self::Media {
                    usage: u16::from_le_bytes([lo, hi]),
                }
            }
            _ => Self::Raw { bytes },
        }
    }
    pub fn entry(&self, slot: usize) -> [u8; 4] {
        match self {
            Self::Unassigned => [0x13, 0, 0, 0],
            Self::Hotkey { modifiers, key } => [0x20, *modifiers, *key, 0],
            Self::Media { usage } => [0x30, *usage as u8, (*usage >> 8) as u8, 0],
            Self::Macro { .. } => {
                let (m, k) = trigger(slot);
                [0x20, m, k, 0]
            }
            Self::Raw { bytes } => *bytes,
        }
    }
    pub fn label(&self) -> String {
        match self {
            Self::Unassigned => "Unassigned".into(),
            Self::Hotkey { modifiers, key } => catalog::chord_name(*modifiers, *key),
            Self::Media { usage } => catalog::MEDIA
                .iter()
                .find(|(id, _)| id == usage)
                .map(|(_, n)| n.to_string())
                .unwrap_or_else(|| format!("Media {usage:04X}")),
            Self::Macro { steps } => format!("Macro · {} steps", steps.len()),
            Self::Raw { bytes } => format!("Preserved {:02X?}", bytes),
        }
    }
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Raw { bytes } if !matches!(Self::from_entry(*bytes), Self::Raw { .. }) => {
                Err("Known bindings must use their typed assignment, not raw bytes.".into())
            }
            Self::Hotkey { key, .. } if !valid_key(*key) => {
                Err("Choose a supported keyboard key.".into())
            }
            Self::Media { usage } if !catalog::MEDIA.iter().any(|(id, _)| id == usage) => {
                Err("Choose a supported media action.".into())
            }
            Self::Macro { steps } => validate_steps(steps),
            _ => Ok(()),
        }
    }
}

pub fn valid_key(key: u8) -> bool {
    catalog::keys().iter().any(|(id, _)| *id == key)
}

pub fn validate_steps(steps: &[MacroStep]) -> Result<()> {
    if steps.is_empty() || steps.len() > 64 {
        return Err("Macros need 1-64 steps.".into());
    }
    let mut duration = 0u64;
    let mut text_size = 0;
    for step in steps {
        match step {
            MacroStep::Hotkey { key, .. } if !valid_key(*key) => {
                return Err("Invalid macro key.".into());
            }
            MacroStep::Delay { ms } => duration += *ms as u64,
            MacroStep::Text { text } => text_size += text.encode_utf16().count(),
            MacroStep::Media { usage } if !catalog::MEDIA.iter().any(|(id, _)| id == usage) => {
                return Err("Invalid macro media action.".into());
            }
            _ => (),
        }
    }
    if duration > 60_000 || text_size > 4096 {
        return Err("Limit macros to 60 seconds of delay and 4096 text characters.".into());
    }
    Ok(())
}
