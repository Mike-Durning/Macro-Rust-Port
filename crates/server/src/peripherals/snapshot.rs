use super::naga_x::Session;
use anyhow::{anyhow, ensure};
use macro_core::naga::{
    controls::CONTROL_IDS,
    lighting::{self, LightingZone},
    model::MouseSnapshot,
    protocol,
};

impl Session {
    pub fn snapshot(&self) -> anyhow::Result<MouseSnapshot> {
        let firmware = self.query(protocol::firmware())?;
        ensure!(
            firmware[..2] == [1, 0],
            "This Naga X firmware is not validated for editing"
        );
        let serial = self.query(protocol::serial())?;
        let serial = std::str::from_utf8(&serial[..22])?
            .trim_end_matches('\0')
            .to_string();
        ensure!(
            !serial.is_empty(),
            "Naga X did not return its serial number"
        );
        let polling = self.query(protocol::polling_rate())?;
        let polling_rate = match polling[0] {
            1 => 1000,
            2 => 500,
            8 => 125,
            _ => return Err(anyhow!("Unknown Naga X polling rate")),
        };
        let dpi = self.query(protocol::dpi())?;
        let mut levels = [0; 2];
        for (index, zone) in LightingZone::ALL.into_iter().enumerate() {
            let reply = self.query(lighting::brightness(zone))?;
            levels[index] = lighting::decode_brightness(zone, &reply).map_err(|e| anyhow!(e))?;
        }
        let buttons = self.query(protocol::button_ids())?;
        ensure!(
            buttons[0] == CONTROL_IDS.len() as u8,
            "Unexpected Naga X button count"
        );
        let mut actual = buttons[1..19].to_vec();
        let mut expected = CONTROL_IDS.to_vec();
        actual.sort_unstable();
        expected.sort_unstable();
        ensure!(
            actual == expected,
            "Naga X physical button layout differs from the supported layout"
        );
        let mut functions = [[0; 7]; 18];
        for (index, id) in CONTROL_IDS.into_iter().enumerate() {
            let binding = self.query(protocol::binding(id))?;
            ensure!(
                binding[0] == 0 && binding[1] == id,
                "Naga X returned a binding for another control"
            );
            // Reply byte 2 is not the base-layer request selector. Preserve only function bytes.
            functions[index].copy_from_slice(&binding[3..10]);
        }
        ensure!(
            self.query(protocol::dpi())? == dpi,
            "DPI changed while reading. Waiting for the next connection read."
        );
        Ok(MouseSnapshot {
            firmware: firmware[..2].try_into().unwrap(),
            serial,
            polling_rate,
            dpi_x: u16::from_be_bytes([dpi[1], dpi[2]]),
            dpi_y: u16::from_be_bytes([dpi[3], dpi[4]]),
            brightness: levels[0],
            side_brightness: levels[1],
            functions,
        })
    }
}
