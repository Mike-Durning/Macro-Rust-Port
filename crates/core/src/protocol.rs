use crate::{FIRMWARE, PRODUCT_ID, Result, model::DeviceInfo};
pub type Report = [u8; 64];
// The normal key table uses selector 0. Metadata's current_layer=1 is not a selector.
const BASE_KEYMAP: u8 = 0;

fn frame(bytes: &[u8]) -> Report {
    let mut report = [0; 64];
    report[..bytes.len()].copy_from_slice(bytes);
    report
}
pub fn info() -> Report {
    frame(&[6, 5])
}
pub fn read_lighting() -> Report {
    frame(&[6, 10])
}
pub fn read_table(offset: u8) -> Report {
    frame(&[6, 8, 58, offset, 0, 0, BASE_KEYMAP])
}
pub fn write_entry(slot: usize, entry: [u8; 4]) -> Result<Report> {
    if slot >= 25 {
        return Err("Invalid control.".into());
    }
    let mut r = frame(&[6, 16, 7, (slot * 4) as u8, 0, 0, BASE_KEYMAP, 0]);
    r[8..12].copy_from_slice(&entry);
    Ok(r)
}
pub fn write_lighting(block: [u8; 11]) -> Report {
    let mut r = frame(&[6, 11, 11, 0, 0]);
    r[5..16].copy_from_slice(&block);
    r
}
pub fn matches(request: &Report, reply: &Report) -> bool {
    if reply[0] != 0xAA {
        return false;
    }
    match request[1] {
        5 => reply[1] == 5 && reply[2] >= 14,
        8 => reply[1] == 7 && reply[2] == 58 && reply[3..7] == request[3..7],
        10 => reply[1] == 10 && reply[2] == 11,
        11 => reply[1] == 11 && reply[2] == 1 && reply[3..16] == request[3..16],
        16 => {
            reply[1] == 16
                && reply[2] == 1
                && reply[3..7] == request[3..7]
                && reply[8..12] == request[8..12]
        }
        _ => false,
    }
}
pub fn parse_info(reply: &Report, serial: String) -> Result<DeviceInfo> {
    if !matches(&info(), reply) {
        return Err("Invalid device metadata.".into());
    }
    let info = DeviceInfo {
        product_id: u16::from_le_bytes([reply[7], reply[8]]),
        firmware: u16::from_le_bytes([reply[9], reply[10]]),
        profile_count: reply[15],
        current_profile: reply[16],
        layer_count: reply[17],
        current_layer: reply[18],
        serial,
    };
    if info.product_id != PRODUCT_ID
        || info.firmware != FIRMWARE
        || info.layer_count != 1
        || info.current_layer != 1
        || info.profile_count == 0
        || info.current_profile >= info.profile_count
    {
        return Err(format!(
            "Unsupported device metadata: {info:?}. No writes permitted."
        ));
    }
    Ok(info)
}
