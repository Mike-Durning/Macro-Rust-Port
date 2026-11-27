use anyhow::{Context, bail};
use hidapi::{HidApi, HidDevice};
use macro_core::{
    PRODUCT_ID, VENDOR_ID,
    protocol::{self, Report},
};
use std::time::{Duration, Instant};

pub struct Channel {
    device: HidDevice,
    pub serial: String,
}

impl Channel {
    pub fn connected_serial() -> anyhow::Result<Option<String>> {
        let api = HidApi::new()?;
        let devices: Vec<_> = api.device_list().filter(|d| matches_device(d)).collect();
        Ok(if devices.len() == 1 {
            Some(devices[0].serial_number().unwrap_or("").into())
        } else {
            None
        })
    }
    pub fn open() -> anyhow::Result<Self> {
        let api = HidApi::new().context("Enumerating Windows HID devices")?;
        let devices: Vec<_> = api.device_list().filter(|d| matches_device(d)).collect();
        if devices.len() != 1 {
            bail!(
                "Connect exactly one SIDE-KEYBOARD 6D7D:DCFC by USB. Found {} configuration interfaces.",
                devices.len()
            );
        }
        let info = devices[0];
        let device = info
            .open_device(&api)
            .context("Opening MI_02 with the Windows HID driver")?;
        Ok(Self {
            device,
            serial: info.serial_number().unwrap_or("").to_string(),
        })
    }
    pub fn query(&self, request: Report) -> anyhow::Result<Report> {
        let mut buffer = [0u8; 65];
        // Drain stale replies, but bound the drain even with a noisy/disconnected device.
        for _ in 0..32 {
            if self.device.read_timeout(&mut buffer, 0)? == 0 {
                break;
            }
        }
        let mut outgoing = [0u8; 65];
        outgoing[1..].copy_from_slice(&request);
        let send = || -> anyhow::Result<()> {
            // windows-native 2.6.7 reports 0 for a successful synchronous WriteFile.
            // Either path still requires the strict firmware acknowledgement below.
            let count = self.device.write(&outgoing)?;
            if count != 0 && count != 65 {
                bail!("Incomplete HID write");
            }
            Ok(())
        };
        send()?;
        let start = Instant::now();
        let mut last_send = start;
        while start.elapsed() < Duration::from_millis(1500) {
            let count = self
                .device
                .read_timeout(&mut buffer, 100)
                .context("Reading HID response")?;
            let data = if count == 65 && buffer[0] == 0 {
                &buffer[1..65]
            } else {
                &buffer[..count]
            };
            if let Ok(reply) = <&[u8; 64]>::try_from(data)
                && protocol::matches(&request, reply)
            {
                return Ok(*reply);
            }
            // Repetition is safe only for the three reads. Mutations are sent once.
            if matches!(request[1], 5 | 8 | 10) && last_send.elapsed() > Duration::from_millis(450)
            {
                send()?;
                last_send = Instant::now();
            }
        }
        bail!(
            "Timed out waiting for validated HID acknowledgement for command {:02X}",
            request[1]
        )
    }
}

fn matches_device(d: &hidapi::DeviceInfo) -> bool {
    d.vendor_id() == VENDOR_ID
        && d.product_id() == PRODUCT_ID
        && d.usage_page() == 0xFF00
        && d.usage() == 2
        && d.path()
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains("mi_02")
}
