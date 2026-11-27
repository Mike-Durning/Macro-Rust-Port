use super::discovery::is_configuration_interface;
use anyhow::{Context, ensure};
use hidapi::{HidApi, HidDevice};
use macro_core::peripherals::PeripheralIdentity;
use std::ffi::CString;

/// Own the exact configuration handle. Only typed Naga X requests reach transport.
pub(super) struct Session {
    device: HidDevice,
    pub path: CString,
    pub identity: PeripheralIdentity,
}

impl Session {
    pub fn query(&self, request: macro_core::naga::protocol::Request) -> anyhow::Result<[u8; 80]> {
        super::transport::exchange(&self.device, request)
    }
    pub fn open(api: &HidApi) -> anyhow::Result<Self> {
        let candidates: Vec<_> = api
            .device_list()
            .filter(|info| is_configuration_interface(info))
            .collect();
        ensure!(
            candidates.len() == 1,
            "Connect exactly one Razer Naga X. Found {} configuration interfaces.",
            candidates.len()
        );
        let info = candidates[0];
        let device = info
            .open_device(api)
            .context("Opening the Naga X HID interface with the Windows driver")?;
        let opened = device.get_device_info()?;
        ensure!(
            is_configuration_interface(&opened) && opened.path() == info.path(),
            "The opened HID interface is not the selected Naga X"
        );
        let mut descriptor = [0; 4096];
        let descriptor_bytes = device
            .get_report_descriptor(&mut descriptor)
            .context("Reading the Naga X HID descriptor")?;
        ensure!(descriptor_bytes > 0, "The Naga X HID descriptor is empty");
        let identity = PeripheralIdentity {
            product: opened.product_string().unwrap_or("Razer Naga X").into(),
            manufacturer: opened.manufacturer_string().map(String::from),
            interface_number: opened.interface_number(),
            descriptor_bytes,
        };
        Ok(Self {
            device,
            path: info.path().into(),
            identity,
        })
    }

    pub fn check(&self) -> anyhow::Result<()> {
        let mut descriptor = [0; 4096];
        ensure!(
            self.device.get_report_descriptor(&mut descriptor)? == self.identity.descriptor_bytes,
            "The Naga X HID descriptor changed. Connect again."
        );
        Ok(())
    }
}
