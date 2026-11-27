use serde::{Deserialize, Serialize};

pub const NAGA_X_VENDOR_ID: u16 = 0x1532;
pub const NAGA_X_PRODUCT_ID: u16 = 0x0096;

/// Descriptor access is separate from the SIDE-KEYBOARD configuration protocol.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeripheralIdentity {
    pub product: String,
    pub manufacturer: Option<String>,
    pub interface_number: i32,
    pub descriptor_bytes: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeripheralStatus {
    #[serde(default)]
    pub read_generation: u64,
    pub interfaces: usize,
    pub connection: Option<PeripheralIdentity>,
    pub error: Option<String>,
    #[serde(default)]
    pub snapshot: Option<crate::naga::model::MouseSnapshot>,
    /// Last color acknowledged by this app; it is not hardware effect readback.
    #[serde(default)]
    pub last_lighting_color: Option<[u8; 3]>,
}
