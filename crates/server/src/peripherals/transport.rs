use anyhow::{Context, anyhow, bail};
use hidapi::HidDevice;
use macro_core::naga::protocol::Request;
use std::time::{Duration, Instant};

pub(super) fn exchange(device: &HidDevice, request: Request) -> anyhow::Result<[u8; 80]> {
    let mut outgoing = [0; 91];
    outgoing[1..].copy_from_slice(request.bytes());
    device
        .send_feature_report(&outgoing)
        .context("Sending Naga X configuration request")?;
    let deadline = Instant::now() + Duration::from_millis(1000);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
        let mut incoming = [0; 91];
        let count = device
            .get_feature_report(&mut incoming)
            .context("Reading Naga X response")?;
        let payload = match count {
            91 if incoming[0] == 0 => &incoming[1..],
            90 => &incoming[..90],
            _ => bail!("Naga X returned an incomplete feature report ({count} bytes)"),
        };
        if let Some(args) = request.response(payload).map_err(|e| anyhow!(e))? {
            return Ok(args);
        }
    }
    bail!("Timed out waiting for the matching Naga X response; no request was resent")
}
