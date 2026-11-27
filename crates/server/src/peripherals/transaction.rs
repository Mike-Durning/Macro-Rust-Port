use super::naga_x::Session;
use anyhow::{anyhow, ensure};
use macro_core::naga::{
    bindings::MouseBinding,
    commands,
    lighting::{self, LightingZone},
    model::{MouseApplyRequest, MouseChange, MouseSnapshot, brightness_value},
    protocol::Request,
};

pub(super) trait MouseIo {
    fn read_settings(&mut self) -> anyhow::Result<MouseSnapshot>;
    fn send(&mut self, request: Request) -> anyhow::Result<()>;
}

impl MouseIo for Session {
    fn read_settings(&mut self) -> anyhow::Result<MouseSnapshot> {
        self.snapshot()
    }
    fn send(&mut self, request: Request) -> anyhow::Result<()> {
        self.query(request).map(|_| ())
    }
}

pub(super) fn apply(
    mouse: &mut impl MouseIo,
    request: MouseApplyRequest,
) -> anyhow::Result<MouseSnapshot> {
    request.change.validate().map_err(|e| anyhow!(e))?;
    let before = mouse.read_settings()?;
    ensure!(
        before == request.expected,
        "Mouse settings changed. Reconnecting before further edits."
    );
    let mut target = before.clone();
    let mut writes = Vec::new();
    match request.change {
        MouseChange::Binding { control, binding } => {
            if let MouseBinding::Preserved { function } = binding {
                ensure!(
                    function == before.functions[control],
                    "Unknown device functions can only be preserved in place"
                );
            }
            target.functions[control] = binding.function();
            if target.functions[control] != before.functions[control] {
                writes.push(commands::set_binding(control, &binding).map_err(|e| anyhow!(e))?);
            }
        }
        MouseChange::PollingRate { hz } => {
            target.polling_rate = hz;
            if hz != before.polling_rate {
                writes.push(commands::set_polling(hz).map_err(|e| anyhow!(e))?);
            }
        }
        MouseChange::Dpi { dpi } => {
            target.dpi_x = dpi;
            target.dpi_y = dpi;
            if dpi != before.dpi_x || dpi != before.dpi_y {
                writes.push(commands::set_dpi(dpi).map_err(|e| anyhow!(e))?);
            }
        }
        MouseChange::Brightness { percent } => {
            apply_lighting(&mut target, &mut writes, None, brightness_value(percent));
        }
        MouseChange::Lighting { color, level } => {
            apply_lighting(&mut target, &mut writes, color, level);
        }
        MouseChange::Defaults => {
            target.polling_rate = 1000;
            target.dpi_x = 1000;
            target.dpi_y = 1000;
            if before.polling_rate != 1000 {
                writes.push(commands::set_polling(1000).map_err(|e| anyhow!(e))?);
            }
            if before.dpi_x != 1000 || before.dpi_y != 1000 {
                writes.push(commands::set_dpi(1000).map_err(|e| anyhow!(e))?);
            }
            apply_lighting(
                &mut target,
                &mut writes,
                Some(lighting::DEFAULT_COLOR),
                brightness_value(10),
            );
        }
    }
    if writes.is_empty() {
        return Ok(before);
    }
    for write in writes {
        mouse.send(write)?;
    }
    let actual = mouse.read_settings()?;
    ensure!(
        actual == target,
        "Naga X readback did not match. Automatic writes stopped; refresh settings."
    );
    Ok(actual)
}

fn apply_lighting(
    target: &mut MouseSnapshot,
    writes: &mut Vec<Request>,
    color: Option<[u8; 3]>,
    level: u8,
) {
    target.brightness = level;
    target.side_brightness = level;
    if let Some(rgb) = color {
        for zone in LightingZone::ALL {
            writes.push(lighting::static_color(zone, rgb));
        }
    }
    for zone in LightingZone::ALL {
        writes.push(lighting::set_brightness(zone, level));
    }
}

#[cfg(test)]
#[path = "transaction_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "test_device.rs"]
mod test_device;

#[cfg(test)]
#[path = "lighting_tests.rs"]
mod lighting_tests;

#[cfg(test)]
#[path = "profile_transaction_tests.rs"]
mod profile_tests;
