use crate::Result;

pub const REPORT_LEN: usize = 90;

/// Only typed constructors may produce a device request; HTTP accepts no packets.
pub struct Request([u8; REPORT_LEN]);

impl Request {
    pub fn bytes(&self) -> &[u8; REPORT_LEN] {
        &self.0
    }

    pub fn response(&self, data: &[u8]) -> Result<Option<[u8; 80]>> {
        if data.len() != REPORT_LEN {
            return Err("Incomplete Naga X response".into());
        }
        if data[1] != self.0[1]
            || data[2..5] != [0, 0, 0]
            || data[6..8] != self.0[6..8]
            || data[88] != checksum(data)
            || data[89] != 0
        {
            return Ok(None);
        }
        if data[5] > 80 {
            return Err("Invalid Naga X response size".into());
        }
        if self.0[7] & 0x80 != 0 && data[5] < self.0[5] {
            return Err("Naga X response omitted requested fields".into());
        }
        match data[0] {
            0 | 1 => Ok(None),
            2 => Ok(Some(data[8..88].try_into().unwrap())),
            status => Err(format!(
                "Naga X rejected {:02X}/{:02X}: status {status:02X}",
                self.0[6], self.0[7]
            )),
        }
    }
}

fn checksum(data: &[u8]) -> u8 {
    data[2..88].iter().fold(0, |sum, b| sum ^ b)
}

pub(super) fn request(class: u8, command: u8, size: u8, args: &[u8]) -> Request {
    assert!(args.len() <= size as usize && size <= 80);
    let mut data = [0; REPORT_LEN];
    data[1] = 0x1f;
    data[5..8].copy_from_slice(&[size, class, command]);
    data[8..8 + args.len()].copy_from_slice(args);
    data[88] = checksum(&data);
    Request(data)
}

pub fn firmware() -> Request {
    request(0, 0x81, 2, &[])
}
pub fn serial() -> Request {
    request(0, 0x82, 22, &[])
}
pub fn polling_rate() -> Request {
    request(0, 0x85, 1, &[])
}
pub fn dpi() -> Request {
    request(4, 0x85, 7, &[0])
}
pub fn button_ids() -> Request {
    request(2, 0x84, 22, &[])
}
pub fn binding(button: u8) -> Request {
    request(2, 0x8c, 10, &[0, button, 0])
}
