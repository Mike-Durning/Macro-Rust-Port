pub mod bindings;
pub mod catalog;
mod controls;
pub mod lighting;
pub mod model;
pub mod naga;
pub mod peripherals;
pub mod profile_names;
pub mod profiles;
pub mod protocol;

pub use controls::{KnobAction, control_name};

pub const VENDOR_ID: u16 = 0x6D7D;
pub const PRODUCT_ID: u16 = 0xDCFC;
pub const FIRMWARE: u16 = 101;
pub const SLOT_COUNT: usize = 25;
pub type Result<T> = std::result::Result<T, String>;
