use super::{Board, transport::Channel};
use anyhow::{anyhow, ensure};
use macro_core::{
    model::{DeviceInfo, Snapshot},
    protocol,
};

pub struct LiveBoard {
    channel: Channel,
}
impl LiveBoard {
    pub fn open() -> anyhow::Result<Self> {
        Ok(Self {
            channel: Channel::open()?,
        })
    }
}

impl Board for LiveBoard {
    fn lighting_snapshot(&mut self) -> anyhow::Result<(DeviceInfo, [u8; 11])> {
        let info = protocol::parse_info(
            &self.channel.query(protocol::info())?,
            self.channel.serial.clone(),
        )
        .map_err(|e| anyhow!(e))?;
        let reply = self.channel.query(protocol::read_lighting())?;
        Ok((info, reply[5..16].try_into().unwrap()))
    }
    fn snapshot(&mut self) -> anyhow::Result<Snapshot> {
        let channel = &self.channel;
        let info = protocol::parse_info(&channel.query(protocol::info())?, channel.serial.clone())
            .map_err(|e| anyhow!(e))?;
        let mut table = [0u8; 112];
        for offset in [0u8, 56] {
            let reply = channel.query(protocol::read_table(offset))?;
            table[offset as usize..offset as usize + 56].copy_from_slice(&reply[8..64]);
        }
        let entries = table[..100]
            .chunks_exact(4)
            .map(|c| c.try_into().unwrap())
            .collect();
        let light = channel.query(protocol::read_lighting())?;
        let lighting = light[5..16].try_into().unwrap();
        // An external profile switch during the read must never create a mixed snapshot.
        let after = protocol::parse_info(&channel.query(protocol::info())?, channel.serial.clone())
            .map_err(|e| anyhow!(e))?;
        ensure!(
            info == after,
            "Device profile changed during the read. Refresh and try again."
        );
        Ok(Snapshot {
            device: info,
            entries,
            lighting,
        })
    }
    fn write_entry(&mut self, slot: usize, entry: [u8; 4]) -> anyhow::Result<()> {
        let request = protocol::write_entry(slot, entry).map_err(|e| anyhow!(e))?;
        self.channel.query(request)?;
        Ok(())
    }
    fn write_lighting(&mut self, block: [u8; 11]) -> anyhow::Result<()> {
        self.channel.query(protocol::write_lighting(block))?;
        Ok(())
    }
}
