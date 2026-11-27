mod live;
mod transaction;
mod transport;
pub use live::LiveBoard;
use macro_core::model::{DeviceInfo, Snapshot};
pub use transaction::{apply, apply_lighting, target};
pub fn connected_serial() -> anyhow::Result<Option<String>> {
    transport::Channel::connected_serial()
}

pub trait Board {
    fn snapshot(&mut self) -> anyhow::Result<Snapshot>;
    fn lighting_snapshot(&mut self) -> anyhow::Result<(DeviceInfo, [u8; 11])>;
    fn write_entry(&mut self, slot: usize, entry: [u8; 4]) -> anyhow::Result<()>;
    fn write_lighting(&mut self, block: [u8; 11]) -> anyhow::Result<()>;
}
