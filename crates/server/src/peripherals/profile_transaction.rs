use super::transaction::MouseIo;
use anyhow::{anyhow, ensure};
use macro_core::naga::{
    commands,
    lighting::{self, LightingZone},
    model::MouseSnapshot,
    profiles::MouseProfileApplyRequest,
};

pub(super) fn apply(
    mouse: &mut impl MouseIo,
    request: MouseProfileApplyRequest,
    current_color: Option<[u8; 3]>,
) -> anyhow::Result<MouseSnapshot> {
    request.profile.validate().map_err(anyhow::Error::msg)?;
    let before = mouse.read_settings()?;
    ensure!(
        before == request.expected,
        "Mouse settings changed. Reconnecting before further edits."
    );
    let profile = request.profile;
    let target = profile.target(&before).map_err(anyhow::Error::msg)?;
    let mut writes = Vec::new();
    for (index, binding) in profile.bindings.iter().enumerate() {
        if target.functions[index] != before.functions[index] {
            writes.push(commands::set_binding(index, binding).map_err(|e| anyhow!(e))?);
        }
    }
    if target.polling_rate != before.polling_rate {
        writes.push(commands::set_polling(target.polling_rate).map_err(|e| anyhow!(e))?);
    }
    if (target.dpi_x, target.dpi_y) != (before.dpi_x, before.dpi_y) {
        writes.push(commands::set_dpi_axes(target.dpi_x, target.dpi_y).map_err(|e| anyhow!(e))?);
    }
    let color_changed = profile.color.is_some() && profile.color != current_color;
    if color_changed {
        for zone in LightingZone::ALL {
            writes.push(lighting::static_color(zone, profile.color.unwrap()));
        }
    }
    for (zone, level, old) in [
        (
            LightingZone::ScrollWheel,
            target.brightness,
            before.brightness,
        ),
        (
            LightingZone::SideButtons,
            target.side_brightness,
            before.side_brightness,
        ),
    ] {
        if color_changed || level != old {
            writes.push(lighting::set_brightness(zone, level));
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
        "Mouse profile readback did not match. Reconnecting before further edits."
    );
    Ok(actual)
}
