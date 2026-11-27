use serde::{Deserialize, Serialize};

const STORAGE_KEY: &str = "macro-rust-port.sidebar";
pub(super) const MIN_WIDTH: i32 = 180;
pub(super) const MAX_WIDTH: i32 = 360;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(default)]
pub(super) struct SidebarPreferences {
    pub width: i32,
    pub collapsed: bool,
}

impl Default for SidebarPreferences {
    fn default() -> Self {
        Self {
            width: 224,
            collapsed: false,
        }
    }
}

impl SidebarPreferences {
    pub fn load() -> Self {
        let mut preferences: Self = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        preferences.resize(preferences.width);
        preferences
    }

    pub fn resize(&mut self, width: i32) {
        self.width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    }

    pub fn save(self) {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            && let Ok(value) = serde_json::to_string(&self)
        {
            let _ = storage.set_item(STORAGE_KEY, &value);
        }
    }
}
