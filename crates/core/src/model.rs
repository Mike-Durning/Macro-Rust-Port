use crate::{bindings::Binding, lighting::LightingSettings};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub product_id: u16,
    pub firmware: u16,
    pub profile_count: u8,
    pub current_profile: u8,
    pub layer_count: u8,
    pub current_layer: u8,
    pub serial: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub device: DeviceInfo,
    pub entries: Vec<[u8; 4]>,
    pub lighting: [u8; 11],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub format_version: u8,
    pub id: String,
    pub name: String,
    pub bindings: Vec<Binding>,
    pub lighting: LightingSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RuntimeStatus {
    pub enabled_macros: usize,
    pub busy: bool,
    pub completed: u64,
    pub last_error: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AppState {
    #[serde(default)]
    pub read_generation: u64,
    pub snapshot: Option<Snapshot>,
    pub profiles: Vec<ProfileSummary>,
    pub active_profile: Option<String>,
    pub runtime: RuntimeStatus,
    pub device_error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApplyRequest {
    pub profile: Profile,
    pub expected: Snapshot,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApplyResponse {
    pub profile: Profile,
    pub state: AppState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IdRequest {
    pub id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RenameProfileRequest {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProfileExport {
    pub path: String,
}
